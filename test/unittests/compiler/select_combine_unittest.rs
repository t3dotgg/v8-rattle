// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/select-combine-unittest.cc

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
use crate::src::base::logging::{check_eq_2, check_eq_3, unreachable};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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
    pub vptr: *const rt::Table,
    pub m: *mut BufferedRawMachineAssemblerTester<ResultType>,
    pub config: GraphConfig,
    pub cmpw: CompareWrapper,
    pub binw: IntBinopWrapper<CondType>,
    pub bin_node: *mut Node,
    pub select: *mut Node,
    pub blocka: RawMachineLabel,
    pub blockb: RawMachineLabel,
    pub _of: std::marker::PhantomData<(CondType, ResultType)>,
}

impl ConditionalSelectGen<u32, f64> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CONDITIONAL_SELECT_GEN_F64_U32_VTABLE);
        RawMachineLabel::destroy(&raw mut (*this).blockb);
        RawMachineLabel::destroy(&raw mut (*this).blocka);
    }

    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<f64>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: rt::table!(CONDITIONAL_SELECT_GEN_F64_U32_VTABLE),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<u32>::new(bin_op),
            bin_node: std::ptr::null_mut::<Node>(),
            select: std::ptr::null_mut::<Node>(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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

impl ConditionalSelectGen<u32, f32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CONDITIONAL_SELECT_GEN_F32_U32_VTABLE);
        RawMachineLabel::destroy(&raw mut (*this).blockb);
        RawMachineLabel::destroy(&raw mut (*this).blocka);
    }

    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<f32>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: rt::table!(CONDITIONAL_SELECT_GEN_F32_U32_VTABLE),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<u32>::new(bin_op),
            bin_node: std::ptr::null_mut::<Node>(),
            select: std::ptr::null_mut::<Node>(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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

impl ConditionalSelectGen<u32, u32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CONDITIONAL_SELECT_GEN_U32_U32_VTABLE);
        RawMachineLabel::destroy(&raw mut (*this).blockb);
        RawMachineLabel::destroy(&raw mut (*this).blocka);
    }

    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<u32>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: rt::table!(CONDITIONAL_SELECT_GEN_U32_U32_VTABLE),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<u32>::new(bin_op),
            bin_node: std::ptr::null_mut::<Node>(),
            select: std::ptr::null_mut::<Node>(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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

impl ConditionalSelectGen<u32, usize> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CONDITIONAL_SELECT_GEN_USIZE_U32_VTABLE);
        RawMachineLabel::destroy(&raw mut (*this).blockb);
        RawMachineLabel::destroy(&raw mut (*this).blocka);
    }

    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<usize>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: rt::table!(CONDITIONAL_SELECT_GEN_USIZE_U32_VTABLE),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<u32>::new(bin_op),
            bin_node: std::ptr::null_mut::<Node>(),
            select: std::ptr::null_mut::<Node>(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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

impl ConditionalSelectGen<usize, f64> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CONDITIONAL_SELECT_GEN_F64_USIZE_VTABLE);
        RawMachineLabel::destroy(&raw mut (*this).blockb);
        RawMachineLabel::destroy(&raw mut (*this).blocka);
    }

    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<f64>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: rt::table!(CONDITIONAL_SELECT_GEN_F64_USIZE_VTABLE),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<usize>::new(bin_op),
            bin_node: std::ptr::null_mut::<Node>(),
            select: std::ptr::null_mut::<Node>(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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

impl ConditionalSelectGen<usize, f32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CONDITIONAL_SELECT_GEN_F32_USIZE_VTABLE);
        RawMachineLabel::destroy(&raw mut (*this).blockb);
        RawMachineLabel::destroy(&raw mut (*this).blocka);
    }

    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<f32>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: rt::table!(CONDITIONAL_SELECT_GEN_F32_USIZE_VTABLE),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<usize>::new(bin_op),
            bin_node: std::ptr::null_mut::<Node>(),
            select: std::ptr::null_mut::<Node>(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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

impl ConditionalSelectGen<usize, u32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CONDITIONAL_SELECT_GEN_U32_USIZE_VTABLE);
        RawMachineLabel::destroy(&raw mut (*this).blockb);
        RawMachineLabel::destroy(&raw mut (*this).blocka);
    }

    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<u32>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: rt::table!(CONDITIONAL_SELECT_GEN_U32_USIZE_VTABLE),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<usize>::new(bin_op),
            bin_node: std::ptr::null_mut::<Node>(),
            select: std::ptr::null_mut::<Node>(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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

impl ConditionalSelectGen<usize, usize> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CONDITIONAL_SELECT_GEN_USIZE_USIZE_VTABLE);
        RawMachineLabel::destroy(&raw mut (*this).blockb);
        RawMachineLabel::destroy(&raw mut (*this).blocka);
    }

    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<usize>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: rt::table!(CONDITIONAL_SELECT_GEN_USIZE_USIZE_VTABLE),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<usize>::new(bin_op),
            bin_node: std::ptr::null_mut::<Node>(),
            select: std::ptr::null_mut::<Node>(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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

rt::forward!(ConditionalSelectGen<u32, f64> as Destroy: destroy(this: *mut Self) = ConditionalSelectGen::<u32, f64>::destroy);
rt::forward!(ConditionalSelectGen<u32, f32> as Destroy: destroy(this: *mut Self) = ConditionalSelectGen::<u32, f32>::destroy);
rt::forward!(ConditionalSelectGen<u32, u32> as Destroy: destroy(this: *mut Self) = ConditionalSelectGen::<u32, u32>::destroy);
rt::forward!(ConditionalSelectGen<u32, usize> as Destroy: destroy(this: *mut Self) = ConditionalSelectGen::<u32, usize>::destroy);
rt::forward!(ConditionalSelectGen<usize, f64> as Destroy_2: destroy(this: *mut Self) = ConditionalSelectGen::<usize, f64>::destroy);
rt::forward!(ConditionalSelectGen<usize, f32> as Destroy_2: destroy(this: *mut Self) = ConditionalSelectGen::<usize, f32>::destroy);
rt::forward!(ConditionalSelectGen<usize, u32> as Destroy_2: destroy(this: *mut Self) = ConditionalSelectGen::<usize, u32>::destroy);
rt::forward!(ConditionalSelectGen<usize, usize> as Destroy_2: destroy(this: *mut Self) = ConditionalSelectGen::<usize, usize>::destroy);

impl<CondType: Copy, ResultType: Copy> ConditionalSelectGen<CondType, ResultType> {
    #[inline]
    pub unsafe fn build_graph<T: Copy>(
        this: *mut Self,
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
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
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) where
        T: Is32,
    {
        let zero: *mut Node = if <T as Is32>::is32(this as *const T) {
            RawMachineAssembler::int32_constant(&raw mut (*Self::m(this)).base.base_raw_machine_assembler, 0)
        } else {
            RawMachineAssembler::int64_constant(&raw mut (*Self::m(this)).base.base_raw_machine_assembler, 0)
        };
        (*this).bin_node = RawMachineAssembler::add_node_with_n1_node(
            &raw mut (*Self::m(this)).base.base_raw_machine_assembler,
            (*Self::binw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_raw_machine_assembler)),
            lhs,
            rhs,
        );
        let cond = RawMachineAssembler::add_node_with_n1_node(
            &raw mut (*Self::m(this)).base.base_raw_machine_assembler,
            (*Self::cmpw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_raw_machine_assembler)),
            Self::bin_node(this),
            zero,
        );
        (*this).select = RawMachineAssembler::add_node_with_n1_node_node(
            &raw mut (*Self::m(this)).base.base_raw_machine_assembler,
            selectop,
            cond,
            tval,
            fval,
        );
    }

    #[inline]
    pub unsafe fn add_branch_and_use<T: Copy>(this: *mut Self) -> *mut Node
    where
        T: AddBinopUse,
        BufferedRawMachineAssemblerTester<ResultType>: Return,
    {
        let cond_op: *const Operator = match Node::opcode(Self::select(this)) {
            IrOpcodeValue::Float32Select => MachineOperatorBuilder::float32_less_than(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_raw_machine_assembler,
            )),
            IrOpcodeValue::Float64Select => MachineOperatorBuilder::float64_less_than(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_raw_machine_assembler,
            )),
            IrOpcodeValue::Word32Select => MachineOperatorBuilder::int32_less_than(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_raw_machine_assembler,
            )),
            IrOpcodeValue::Word64Select => MachineOperatorBuilder::int64_less_than(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_raw_machine_assembler,
            )),
            _ => unreachable!(),
        };
        let cond = RawMachineAssembler::add_node_with_n1_node(
            &raw mut (*Self::m(this)).base.base_raw_machine_assembler,
            cond_op,
            Self::select(this),
            Node::input_at(Self::select(this), 1),
        );
        RawMachineAssembler::branch(
            &raw mut (*Self::m(this)).base.base_raw_machine_assembler,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*Self::m(this)).base.base_raw_machine_assembler, Self::blocka(this));
        let res = <T as AddBinopUse>::add_binop_use(this as *mut T);
        <BufferedRawMachineAssemblerTester<ResultType> as Return>::return_(Self::m(this), res);
        RawMachineAssembler::bind(&raw mut (*Self::m(this)).base.base_raw_machine_assembler, Self::blockb(this));
        Self::select(this)
    }

    #[inline]
    pub unsafe fn m(this: *mut Self) -> *mut BufferedRawMachineAssemblerTester<ResultType> { (*this).m }

    #[inline]
    pub unsafe fn config(this: *const Self) -> GraphConfig { (*this).config }

    #[inline]
    pub unsafe fn binw(this: *const Self) -> *const IntBinopWrapper<CondType> { &raw const (*this).binw }

    #[inline]
    pub unsafe fn cmpw(this: *const Self) -> *const CompareWrapper { &raw const (*this).cmpw }

    #[inline]
    pub unsafe fn select(this: *const Self) -> *mut Node { (*this).select }

    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> *mut Node { (*this).bin_node }

    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blocka }

    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blockb }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGenVtable<CondType, ResultType> {
    pub add_binop_use: unsafe fn(*mut ConditionalSelectGen<CondType, ResultType>) -> *mut Node,
    pub is32: unsafe fn(*const ConditionalSelectGen<CondType, ResultType>) -> bool,
    pub _of: std::marker::PhantomData<(CondType, ResultType)>,
}

pub static CONDITIONAL_SELECT_GEN_F64_U32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<u32, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable::<u32, f64> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_F32_U32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<u32, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable::<u32, f32> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_U32_U32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<u32, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable::<u32, u32> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_USIZE_U32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<u32, usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable::<u32, usize> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_F64_USIZE_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<usize, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable::<usize, f64> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_F32_USIZE_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<usize, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable::<usize, f32> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_U32_USIZE_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<usize, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable::<usize, u32> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_USIZE_USIZE_VTABLE: rt::Const<(
    rt::VTable<ConditionalSelectGenVtable<usize, usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConditionalSelectGenVtable::<usize, usize> {
        add_binop_use: |p0| rt::pure_virtual(),
        is32: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub trait AddBinopUse: Sized {
    unsafe fn add_binop_use(this: *mut Self) -> *mut Node;
}

pub trait Is32: Sized {
    unsafe fn is32(this: *const Self) -> bool;
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen<ResultType> {
    pub base: ConditionalSelectGen<u32, ResultType>,
    pub _of: std::marker::PhantomData<ResultType>,
}

impl UInt32ConditionalSelectGen<f64> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<f64>,
        p2: GraphConfig,
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGen::<u32, f64>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(UINT32_CONDITIONAL_SELECT_GEN_F64_VTABLE);
        this
    }

    pub unsafe fn add_binop_use_by_pointer(this: *mut Self) -> *mut Node { Self::add_binop_use(this) }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { true }
}

impl<ResultType: Copy> UInt32ConditionalSelectGen<ResultType> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ConditionalSelectGen<u32, ResultType>: Destroy,
    {
        <ConditionalSelectGen<u32, ResultType> as Destroy>::destroy(this as *mut ConditionalSelectGen<u32, ResultType>);
    }

    #[inline]
    pub unsafe fn add_binop_use(this: *mut Self) -> *mut Node {
        let m = ConditionalSelectGen::<u32, ResultType>::m(this as *mut ConditionalSelectGen<u32, ResultType>);
        let bin_node =
            ConditionalSelectGen::<u32, ResultType>::bin_node(this as *const ConditionalSelectGen<u32, ResultType>);
        let select =
            ConditionalSelectGen::<u32, ResultType>::select(this as *const ConditionalSelectGen<u32, ResultType>);
        let bin_node_use: *mut Node;
        let add_op: *const Operator;
        match Node::opcode(select) {
            IrOpcodeValue::Float32Select => {
                bin_node_use = RawMachineAssembler::round_uint32_to_float32(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    bin_node,
                );
                add_op = MachineOperatorBuilder::float32_add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_raw_machine_assembler,
                ));
            }
            IrOpcodeValue::Float64Select => {
                bin_node_use = RawMachineAssembler::change_uint32_to_float64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    bin_node,
                );
                add_op = MachineOperatorBuilder::float64_add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_raw_machine_assembler,
                ));
            }
            IrOpcodeValue::Word32Select => {
                bin_node_use = bin_node;
                add_op = MachineOperatorBuilder::int32_add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_raw_machine_assembler,
                ));
            }
            IrOpcodeValue::Word64Select => {
                bin_node_use = RawMachineAssembler::change_uint32_to_uint64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    bin_node,
                );
                add_op = MachineOperatorBuilder::int64_add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_raw_machine_assembler,
                ));
            }
            _ => {
                unreachable!();
            }
        }
        RawMachineAssembler::add_node_with_n1_node(
            &raw mut (*m).base.base_raw_machine_assembler,
            add_op,
            select,
            bin_node_use,
        )
    }
}

impl UInt32ConditionalSelectGen<f32> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<f32>,
        p2: GraphConfig,
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGen::<u32, f32>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(UINT32_CONDITIONAL_SELECT_GEN_F32_VTABLE);
        this
    }

    pub unsafe fn add_binop_use_by_pointer(this: *mut Self) -> *mut Node { Self::add_binop_use(this) }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { true }
}

impl UInt32ConditionalSelectGen<u32> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<u32>,
        p2: GraphConfig,
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGen::<u32, u32>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(UINT32_CONDITIONAL_SELECT_GEN_U32_VTABLE);
        this
    }

    pub unsafe fn add_binop_use_by_pointer(this: *mut Self) -> *mut Node { Self::add_binop_use(this) }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { true }
}

impl UInt32ConditionalSelectGen<usize> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<usize>,
        p2: GraphConfig,
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGen::<u32, usize>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(UINT32_CONDITIONAL_SELECT_GEN_USIZE_VTABLE);
        this
    }

    pub unsafe fn add_binop_use_by_pointer(this: *mut Self) -> *mut Node { Self::add_binop_use(this) }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGenVtable<ResultType> {
    pub add_binop_use: unsafe fn(*mut UInt32ConditionalSelectGen<ResultType>) -> *mut Node,
    pub is32: unsafe fn(*const UInt32ConditionalSelectGen<ResultType>) -> bool,
    pub _of: std::marker::PhantomData<ResultType>,
}

impl<ResultType: Copy> rt::Destroy for UInt32ConditionalSelectGen<ResultType>
where
    ConditionalSelectGen<u32, ResultType>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt32ConditionalSelectGen<ResultType>) {
        UInt32ConditionalSelectGen::<ResultType>::destroy(this)
    }
}

pub static UINT32_CONDITIONAL_SELECT_GEN_F64_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGenVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGenVtable::<f64> {
            add_binop_use: UInt32ConditionalSelectGen::<f64>::add_binop_use_by_pointer,
            is32: UInt32ConditionalSelectGen::<f64>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub static UINT32_CONDITIONAL_SELECT_GEN_F32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGenVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGenVtable::<f32> {
            add_binop_use: UInt32ConditionalSelectGen::<f32>::add_binop_use_by_pointer,
            is32: UInt32ConditionalSelectGen::<f32>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub static UINT32_CONDITIONAL_SELECT_GEN_U32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGenVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGenVtable::<u32> {
            add_binop_use: UInt32ConditionalSelectGen::<u32>::add_binop_use_by_pointer,
            is32: UInt32ConditionalSelectGen::<u32>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub static UINT32_CONDITIONAL_SELECT_GEN_USIZE_VTABLE: rt::Const<(
    rt::VTable<UInt32ConditionalSelectGenVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UInt32ConditionalSelectGenVtable::<usize> {
        add_binop_use: UInt32ConditionalSelectGen::<usize>::add_binop_use_by_pointer,
        is32: UInt32ConditionalSelectGen::<usize>::is32,
        _of: std::marker::PhantomData,
    },
},));

impl<ResultType: Copy> AddBinopUse for UInt32ConditionalSelectGen<ResultType> {
    #[inline(always)]
    unsafe fn add_binop_use(this: *mut Self) -> *mut Node {
        UInt32ConditionalSelectGen::<ResultType>::add_binop_use(this)
    }
}

rt::forward!(UInt32ConditionalSelectGen<f64> as Is32: is32(this: *const Self) -> bool = UInt32ConditionalSelectGen::<f64>::is32);
rt::forward!(UInt32ConditionalSelectGen<f32> as Is32: is32(this: *const Self) -> bool = UInt32ConditionalSelectGen::<f32>::is32);
rt::forward!(UInt32ConditionalSelectGen<u32> as Is32: is32(this: *const Self) -> bool = UInt32ConditionalSelectGen::<u32>::is32);
rt::forward!(UInt32ConditionalSelectGen<usize> as Is32: is32(this: *const Self) -> bool = UInt32ConditionalSelectGen::<usize>::is32);

pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen<ResultType> {
    pub base: ConditionalSelectGen<usize, ResultType>,
    pub _of: std::marker::PhantomData<ResultType>,
}

impl UInt64ConditionalSelectGen<f64> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<f64>,
        p2: GraphConfig,
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGen::<usize, f64>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(UINT64_CONDITIONAL_SELECT_GEN_F64_VTABLE);
        this
    }

    pub unsafe fn add_binop_use_by_pointer(this: *mut Self) -> *mut Node { Self::add_binop_use(this) }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { false }
}

impl<ResultType: Copy> UInt64ConditionalSelectGen<ResultType> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ConditionalSelectGen<usize, ResultType>: Destroy_2,
    {
        <ConditionalSelectGen<usize, ResultType> as Destroy_2>::destroy(
            this as *mut ConditionalSelectGen<usize, ResultType>,
        );
    }

    #[inline]
    pub unsafe fn add_binop_use(this: *mut Self) -> *mut Node {
        let m = ConditionalSelectGen::<usize, ResultType>::m(this as *mut ConditionalSelectGen<usize, ResultType>);
        let bin_node =
            ConditionalSelectGen::<usize, ResultType>::bin_node(this as *const ConditionalSelectGen<usize, ResultType>);
        let select =
            ConditionalSelectGen::<usize, ResultType>::select(this as *const ConditionalSelectGen<usize, ResultType>);
        let bin_node_use: *mut Node;
        let add_op: *const Operator;
        match Node::opcode(select) {
            IrOpcodeValue::Float32Select => {
                bin_node_use = RawMachineAssembler::round_uint64_to_float32(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    bin_node,
                );
                add_op = MachineOperatorBuilder::float32_add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_raw_machine_assembler,
                ));
            }
            IrOpcodeValue::Float64Select => {
                bin_node_use = RawMachineAssembler::round_uint64_to_float64(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    bin_node,
                );
                add_op = MachineOperatorBuilder::float64_add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_raw_machine_assembler,
                ));
            }
            IrOpcodeValue::Word32Select => {
                bin_node_use = RawMachineAssembler::truncate_int64_to_int32(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    bin_node,
                );
                add_op = MachineOperatorBuilder::int32_add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_raw_machine_assembler,
                ));
            }
            IrOpcodeValue::Word64Select => {
                bin_node_use = bin_node;
                add_op = MachineOperatorBuilder::int64_add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_raw_machine_assembler,
                ));
            }
            _ => {
                unreachable!();
            }
        }
        RawMachineAssembler::add_node_with_n1_node(
            &raw mut (*m).base.base_raw_machine_assembler,
            add_op,
            select,
            bin_node_use,
        )
    }
}

impl UInt64ConditionalSelectGen<f32> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<f32>,
        p2: GraphConfig,
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGen::<usize, f32>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(UINT64_CONDITIONAL_SELECT_GEN_F32_VTABLE);
        this
    }

    pub unsafe fn add_binop_use_by_pointer(this: *mut Self) -> *mut Node { Self::add_binop_use(this) }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { false }
}

impl UInt64ConditionalSelectGen<u32> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<u32>,
        p2: GraphConfig,
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGen::<usize, u32>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(UINT64_CONDITIONAL_SELECT_GEN_U32_VTABLE);
        this
    }

    pub unsafe fn add_binop_use_by_pointer(this: *mut Self) -> *mut Node { Self::add_binop_use(this) }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { false }
}

impl UInt64ConditionalSelectGen<usize> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<usize>,
        p2: GraphConfig,
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGen::<usize, usize>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(UINT64_CONDITIONAL_SELECT_GEN_USIZE_VTABLE);
        this
    }

    pub unsafe fn add_binop_use_by_pointer(this: *mut Self) -> *mut Node { Self::add_binop_use(this) }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGenVtable<ResultType> {
    pub add_binop_use: unsafe fn(*mut UInt64ConditionalSelectGen<ResultType>) -> *mut Node,
    pub is32: unsafe fn(*const UInt64ConditionalSelectGen<ResultType>) -> bool,
    pub _of: std::marker::PhantomData<ResultType>,
}

impl<ResultType: Copy> rt::Destroy for UInt64ConditionalSelectGen<ResultType>
where
    ConditionalSelectGen<usize, ResultType>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt64ConditionalSelectGen<ResultType>) {
        UInt64ConditionalSelectGen::<ResultType>::destroy(this)
    }
}

pub static UINT64_CONDITIONAL_SELECT_GEN_F64_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGenVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGenVtable::<f64> {
            add_binop_use: UInt64ConditionalSelectGen::<f64>::add_binop_use_by_pointer,
            is32: UInt64ConditionalSelectGen::<f64>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub static UINT64_CONDITIONAL_SELECT_GEN_F32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGenVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGenVtable::<f32> {
            add_binop_use: UInt64ConditionalSelectGen::<f32>::add_binop_use_by_pointer,
            is32: UInt64ConditionalSelectGen::<f32>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub static UINT64_CONDITIONAL_SELECT_GEN_U32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGenVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGenVtable::<u32> {
            add_binop_use: UInt64ConditionalSelectGen::<u32>::add_binop_use_by_pointer,
            is32: UInt64ConditionalSelectGen::<u32>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub static UINT64_CONDITIONAL_SELECT_GEN_USIZE_VTABLE: rt::Const<(
    rt::VTable<UInt64ConditionalSelectGenVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UInt64ConditionalSelectGenVtable::<usize> {
        add_binop_use: UInt64ConditionalSelectGen::<usize>::add_binop_use_by_pointer,
        is32: UInt64ConditionalSelectGen::<usize>::is32,
        _of: std::marker::PhantomData,
    },
},));

impl<ResultType: Copy> AddBinopUse for UInt64ConditionalSelectGen<ResultType> {
    #[inline(always)]
    unsafe fn add_binop_use(this: *mut Self) -> *mut Node {
        UInt64ConditionalSelectGen::<ResultType>::add_binop_use(this)
    }
}

rt::forward!(UInt64ConditionalSelectGen<f64> as Is32: is32(this: *const Self) -> bool = UInt64ConditionalSelectGen::<f64>::is32);
rt::forward!(UInt64ConditionalSelectGen<f32> as Is32: is32(this: *const Self) -> bool = UInt64ConditionalSelectGen::<f32>::is32);
rt::forward!(UInt64ConditionalSelectGen<u32> as Is32: is32(this: *const Self) -> bool = UInt64ConditionalSelectGen::<u32>::is32);
rt::forward!(UInt64ConditionalSelectGen<usize> as Is32: is32(this: *const Self) -> bool = UInt64ConditionalSelectGen::<usize>::is32);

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

impl SelectCombineTestWord32SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            features = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32()
            )
        );
        if !MachineOperatorBuilder::word32_select(RawMachineAssembler::machine(
            rt::base_after::<CallHelper<i32>, _, _>(features),
        ))
        .is_supported()
        {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<u32>::construct_machine_type_u32(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    let lhs = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 3);
                    ConditionalSelectGen::<u32, u32>::build_graph::<UInt32ConditionalSelectGen<u32>>(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::word32_select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_raw_machine_assembler,
                        ))
                        .op(),
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint32_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint32_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = ConditionalSelectGen::<u32, u32>::expected(&raw mut gen_.base, a, b, 2, 1);
                            let actual = BufferedRawMachineAssemblerTester::<u32>::call_i32::<u32>(m, a, b, 2, 1);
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Word32SelectCombineInt32CompareZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 239)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 239), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 239), UniquePtrSelectCombineTestWord32SelectCombineInt32CompareZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SelectCombineTestWord32SelectCombineInt32CompareZeroTest>, UniquePtrSelectCombineTestWord32SelectCombineInt32CompareZeroTest>(TestFactoryImpl::<SelectCombineTestWord32SelectCombineInt32CompareZeroTest>::new_select_combine_test_word32_select_combine_int32_compare_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl SelectCombineTestWord32SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: SelectCombineTestWord32SelectCombineInt32CompareZeroTestVtable {
        destroy: SelectCombineTestWord32SelectCombineInt32CompareZeroTest::destroy,
        delete: |p0| unsafe {
            SelectCombineTestWord32SelectCombineInt32CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SelectCombineTestWord32SelectCombineInt32CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestWord64SelectCombineInt32CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl SelectCombineTestWord64SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            features = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32()
            )
        );
        if !MachineOperatorBuilder::word64_select(RawMachineAssembler::machine(
            rt::base_after::<CallHelper<i32>, _, _>(features),
        ))
        .is_supported()
        {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<usize>::construct_machine_type_usize(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    let lhs = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 3);
                    ConditionalSelectGen::<u32, usize>::build_graph::<UInt32ConditionalSelectGen<usize>>(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::word64_select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_raw_machine_assembler,
                        ))
                        .op(),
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
                            let expected = ConditionalSelectGen::<u32, usize>::expected(&raw mut gen_.base, a, b, c, d);
                            let actual = BufferedRawMachineAssemblerTester::<usize>::call_usize::<u32>(m, a, b, c, d);
                            check_eq_3!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_word64_select_combine_int32_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Word64SelectCombineInt32CompareZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 271)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 271), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 271), UniquePtrSelectCombineTestWord64SelectCombineInt32CompareZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SelectCombineTestWord64SelectCombineInt32CompareZeroTest>, UniquePtrSelectCombineTestWord64SelectCombineInt32CompareZeroTest>(TestFactoryImpl::<SelectCombineTestWord64SelectCombineInt32CompareZeroTest>::new_select_combine_test_word64_select_combine_int32_compare_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl SelectCombineTestWord64SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: SelectCombineTestWord64SelectCombineInt32CompareZeroTestVtable {
        destroy: SelectCombineTestWord64SelectCombineInt32CompareZeroTest::destroy,
        delete: |p0| unsafe {
            SelectCombineTestWord64SelectCombineInt32CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SelectCombineTestWord64SelectCombineInt32CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestFloat32SelectCombineInt32CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl SelectCombineTestFloat32SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            features = RawMachineAssemblerTester::<u32>::construct_machine_type_u32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32()
            )
        );
        if !MachineOperatorBuilder::float32_select(RawMachineAssembler::machine(
            rt::base_after::<CallHelper<u32>, _, _>(features),
        ))
        .is_supported()
        {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f32>::construct_machine_type_f32(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    let lhs = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 3);
                    ConditionalSelectGen::<u32, f32>::build_graph::<UInt32ConditionalSelectGen<f32>>(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::float32_select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_raw_machine_assembler,
                        ))
                        .op(),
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
                                ConditionalSelectGen::<u32, f32>::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual = BufferedRawMachineAssemblerTester::<f32>::call_f32_2::<u32>(m, a, b, 2.0, 1.0);
                            check_float_eq!(expected, actual, c"FloatWrapper(expected) == FloatWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_float32_select_combine_int32_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Float32SelectCombineInt32CompareZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 305)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 305), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 305), UniquePtrSelectCombineTestFloat32SelectCombineInt32CompareZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SelectCombineTestFloat32SelectCombineInt32CompareZeroTest>, UniquePtrSelectCombineTestFloat32SelectCombineInt32CompareZeroTest>(TestFactoryImpl::<SelectCombineTestFloat32SelectCombineInt32CompareZeroTest>::new_select_combine_test_float32_select_combine_int32_compare_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl SelectCombineTestFloat32SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: SelectCombineTestFloat32SelectCombineInt32CompareZeroTestVtable {
        destroy: SelectCombineTestFloat32SelectCombineInt32CompareZeroTest::destroy,
        delete: |p0| unsafe {
            SelectCombineTestFloat32SelectCombineInt32CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SelectCombineTestFloat32SelectCombineInt32CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestFloat64SelectCombineInt32CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl SelectCombineTestFloat64SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            features = RawMachineAssemblerTester::<u32>::construct_machine_type_u32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32()
            )
        );
        if !MachineOperatorBuilder::float64_select(RawMachineAssembler::machine(
            rt::base_after::<CallHelper<u32>, _, _>(features),
        ))
        .is_supported()
        {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f64>::construct_machine_type_f64(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    let lhs = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 3);
                    ConditionalSelectGen::<u32, f64>::build_graph::<UInt32ConditionalSelectGen<f64>>(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::float64_select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_raw_machine_assembler,
                        ))
                        .op(),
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
                                ConditionalSelectGen::<u32, f64>::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual = BufferedRawMachineAssemblerTester::<f64>::call_f64_2::<u32>(m, a, b, 2.0, 1.0);
                            check_double_eq!(expected, actual, c"DoubleWrapper(expected) == DoubleWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_float64_select_combine_int32_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Float64SelectCombineInt32CompareZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 337)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 337), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 337), UniquePtrSelectCombineTestFloat64SelectCombineInt32CompareZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SelectCombineTestFloat64SelectCombineInt32CompareZeroTest>, UniquePtrSelectCombineTestFloat64SelectCombineInt32CompareZeroTest>(TestFactoryImpl::<SelectCombineTestFloat64SelectCombineInt32CompareZeroTest>::new_select_combine_test_float64_select_combine_int32_compare_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl SelectCombineTestFloat64SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: SelectCombineTestFloat64SelectCombineInt32CompareZeroTestVtable {
        destroy: SelectCombineTestFloat64SelectCombineInt32CompareZeroTest::destroy,
        delete: |p0| unsafe {
            SelectCombineTestFloat64SelectCombineInt32CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SelectCombineTestFloat64SelectCombineInt32CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl SelectCombineTestWord32SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            features = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32()
            )
        );
        if !MachineOperatorBuilder::word32_select(RawMachineAssembler::machine(
            rt::base_after::<CallHelper<i32>, _, _>(features),
        ))
        .is_supported()
        {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<u32>::construct_machine_type_u32(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    let lhs = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 3);
                    ConditionalSelectGen::<usize, u32>::build_graph::<UInt64ConditionalSelectGen<u32>>(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::word32_select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_raw_machine_assembler,
                        ))
                        .op(),
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint64_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint64_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = ConditionalSelectGen::<usize, u32>::expected(&raw mut gen_.base, a, b, 2, 1);
                            let actual = BufferedRawMachineAssemblerTester::<u32>::call_i32::<usize>(m, a, b, 2, 1);
                            check_eq_2!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_word32_select_combine_int64_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Word32SelectCombineInt64CompareZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 378)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 378), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 378), UniquePtrSelectCombineTestWord32SelectCombineInt64CompareZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SelectCombineTestWord32SelectCombineInt64CompareZeroTest>, UniquePtrSelectCombineTestWord32SelectCombineInt64CompareZeroTest>(TestFactoryImpl::<SelectCombineTestWord32SelectCombineInt64CompareZeroTest>::new_select_combine_test_word32_select_combine_int64_compare_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl SelectCombineTestWord32SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: SelectCombineTestWord32SelectCombineInt64CompareZeroTestVtable {
        destroy: SelectCombineTestWord32SelectCombineInt64CompareZeroTest::destroy,
        delete: |p0| unsafe {
            SelectCombineTestWord32SelectCombineInt64CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SelectCombineTestWord32SelectCombineInt64CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestWord64SelectCombineInt64CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl SelectCombineTestWord64SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            features = RawMachineAssemblerTester::<u32>::construct_machine_type_u32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32()
            )
        );
        if !MachineOperatorBuilder::word64_select(RawMachineAssembler::machine(
            rt::base_after::<CallHelper<u32>, _, _>(features),
        ))
        .is_supported()
        {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<usize>::construct_machine_type_usize(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    let lhs = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 3);
                    ConditionalSelectGen::<usize, usize>::build_graph::<UInt64ConditionalSelectGen<usize>>(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::word64_select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_raw_machine_assembler,
                        ))
                        .op(),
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
                                ConditionalSelectGen::<usize, usize>::expected(&raw mut gen_.base, a, b, c, d);
                            let actual = BufferedRawMachineAssemblerTester::<usize>::call_usize::<usize>(m, a, b, c, d);
                            check_eq_3!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_word64_select_combine_int64_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Word64SelectCombineInt64CompareZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 410)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 410), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 410), UniquePtrSelectCombineTestWord64SelectCombineInt64CompareZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SelectCombineTestWord64SelectCombineInt64CompareZeroTest>, UniquePtrSelectCombineTestWord64SelectCombineInt64CompareZeroTest>(TestFactoryImpl::<SelectCombineTestWord64SelectCombineInt64CompareZeroTest>::new_select_combine_test_word64_select_combine_int64_compare_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl SelectCombineTestWord64SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: SelectCombineTestWord64SelectCombineInt64CompareZeroTestVtable {
        destroy: SelectCombineTestWord64SelectCombineInt64CompareZeroTest::destroy,
        delete: |p0| unsafe {
            SelectCombineTestWord64SelectCombineInt64CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SelectCombineTestWord64SelectCombineInt64CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestFloat32SelectCombineInt64CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl SelectCombineTestFloat32SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            features = RawMachineAssemblerTester::<u32>::construct_machine_type_u32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32()
            )
        );
        if !MachineOperatorBuilder::float32_select(RawMachineAssembler::machine(
            rt::base_after::<CallHelper<u32>, _, _>(features),
        ))
        .is_supported()
        {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f32>::construct_machine_type_f32(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    let lhs = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 3);
                    ConditionalSelectGen::<usize, f32>::build_graph::<UInt64ConditionalSelectGen<f32>>(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::float32_select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_raw_machine_assembler,
                        ))
                        .op(),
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
                                ConditionalSelectGen::<usize, f32>::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual =
                                BufferedRawMachineAssemblerTester::<f32>::call_f32_2::<usize>(m, a, b, 2.0, 1.0);
                            check_float_eq!(expected, actual, c"FloatWrapper(expected) == FloatWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_float32_select_combine_int64_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Float32SelectCombineInt64CompareZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 444)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 444), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 444), UniquePtrSelectCombineTestFloat32SelectCombineInt64CompareZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SelectCombineTestFloat32SelectCombineInt64CompareZeroTest>, UniquePtrSelectCombineTestFloat32SelectCombineInt64CompareZeroTest>(TestFactoryImpl::<SelectCombineTestFloat32SelectCombineInt64CompareZeroTest>::new_select_combine_test_float32_select_combine_int64_compare_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl SelectCombineTestFloat32SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: SelectCombineTestFloat32SelectCombineInt64CompareZeroTestVtable {
        destroy: SelectCombineTestFloat32SelectCombineInt64CompareZeroTest::destroy,
        delete: |p0| unsafe {
            SelectCombineTestFloat32SelectCombineInt64CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SelectCombineTestFloat32SelectCombineInt64CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestFloat64SelectCombineInt64CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl SelectCombineTestFloat64SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            features = RawMachineAssemblerTester::<u32>::construct_machine_type_u32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32()
            )
        );
        if !MachineOperatorBuilder::float64_select(RawMachineAssembler::machine(
            rt::base_after::<CallHelper<u32>, _, _>(features),
        ))
        .is_supported()
        {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f64>::construct_machine_type_f64(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    let lhs = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 3);
                    ConditionalSelectGen::<usize, f64>::build_graph::<UInt64ConditionalSelectGen<f64>>(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::float64_select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_raw_machine_assembler,
                        ))
                        .op(),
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
                                ConditionalSelectGen::<usize, f64>::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual =
                                BufferedRawMachineAssemblerTester::<f64>::call_f64_2::<usize>(m, a, b, 2.0, 1.0);
                            check_double_eq!(expected, actual, c"DoubleWrapper(expected) == DoubleWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_float64_select_combine_int64_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Float64SelectCombineInt64CompareZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 476)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 476), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(), 476), UniquePtrSelectCombineTestFloat64SelectCombineInt64CompareZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SelectCombineTestFloat64SelectCombineInt64CompareZeroTest>, UniquePtrSelectCombineTestFloat64SelectCombineInt64CompareZeroTest>(TestFactoryImpl::<SelectCombineTestFloat64SelectCombineInt64CompareZeroTest>::new_select_combine_test_float64_select_combine_int64_compare_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl SelectCombineTestFloat64SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: SelectCombineTestFloat64SelectCombineInt64CompareZeroTestVtable {
        destroy: SelectCombineTestFloat64SelectCombineInt64CompareZeroTest::destroy,
        delete: |p0| unsafe {
            SelectCombineTestFloat64SelectCombineInt64CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SelectCombineTestFloat64SelectCombineInt64CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
