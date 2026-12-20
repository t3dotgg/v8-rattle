// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/select-combine-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_e6b1_4e6b1, make_unique_T_712, unique_ptr_0f1b, unique_ptr_1115, unique_ptr_8f0e, unique_ptr_e0ac,
    unique_ptr_e28c, unique_ptr_e570, unique_ptr_eb01,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::raw_machine_assembler::{RawMachineAssembler, RawMachineLabel};
use crate::test_::common::value_helper::{FloatCompareWrapper, ValueHelper};
use crate::test_::unittests::compiler::codegen_tester::{
    BufferedRawMachineAssemblerTester, CompareWrapper, IntBinopWrapper, RawMachineAssemblerTester_i32,
    RawMachineAssemblerTester_u32,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_90ae, CmpEQImpl_e87b};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithIsolateAndZone;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolateAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub type GraphConfig = u32;
pub const kOneUse: GraphConfig = 0;
pub const kTwoUsesOneBlock: GraphConfig = 1;
pub const kTwoUsesTwoBlocks: GraphConfig = 2;

pub static graph_configs: rt::Const<[GraphConfig; 3]> = rt::Const::new([kOneUse, kTwoUsesOneBlock, kTwoUsesTwoBlocks]);

// kOneUse:
// (bin_res = binop lhs, rhs)
// (return (select (compare bin_res, zero, cond), tval, fval))
//
// kTwoUsesOneBlock:
// (bin_res = binop lhs, rhs)
// (return (add (select (compare bin_res, zero, cond), tval, fval), bin_res))
//
// kTwoUsesTwoBlocks:
// Same as above, but the final addition is conditionally executed in a
// different block.
// (bin_res = binop lhs, rhs)
// (select_res = (select (compare bin_res, zero, cond), tval, fval))
// (select_res >= tval)
//   ? (return select_res)
//   : (return (add select_res, bin_res))

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_vtable<CondType, ResultType> {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen<CondType, ResultType>) -> *mut Node,
    pub Is32: unsafe fn(*const ConditionalSelectGen<CondType, ResultType>) -> bool,
    pub _of: std::marker::PhantomData<(CondType, ResultType)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen<CondType, ResultType> {
    pub vptr: *const rt::Table,
    pub m_: *mut BufferedRawMachineAssemblerTester<ResultType>,
    pub config_: GraphConfig,
    pub cmpw_: CompareWrapper,
    pub binw_: IntBinopWrapper<CondType>,
    pub bin_node_: *mut Node,
    pub select_: *mut Node,
    pub blocka_: RawMachineLabel,
    pub blockb_: RawMachineLabel,
    pub _of: std::marker::PhantomData<(CondType, ResultType)>,
}

pub static ConditionalSelectGen_u32_f64_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_vtable<u32, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_vtable::<u32, f64> {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

impl ConditionalSelectGen<u32, f64> {
    #[inline]
    pub unsafe fn select_combine_unittest_dtor_aaa78(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_u32_f64_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }

    #[inline]
    pub unsafe fn select_combine_unittest_new_BufferedRawMachineAssemblerTester_f64_ref_Graph_9561c(
        m: *mut BufferedRawMachineAssemblerTester<f64>,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_f64_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<u32>::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_face9(
        this: *mut Self,
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        Self::select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_ec45b(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<f64>::compiler_Return_Node_ptr_06f15(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<f64>::compiler_Return_Node_ptr_06f15(
                    Self::m(this),
                    UInt32ConditionalSelectGen::<f64>::select_combine_unittest_AddBinopUse_07ec3(
                        this as *mut UInt32ConditionalSelectGen<f64>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<f64>::compiler_Return_Node_ptr_06f15(
                    Self::m(this),
                    Self::select_combine_unittest_AddBranchAndUse_a6afb(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_ec45b(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt32ConditionalSelectGen::<f64>::select_combine_unittest_Is32_const_c3813(
            this as *const UInt32ConditionalSelectGen<f64>,
        ) {
            RawMachineAssembler::Int32Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        } else {
            RawMachineAssembler::Int64Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        };
        (*this).bin_node_ = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::binw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            lhs,
            rhs,
        );
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::cmpw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            Self::bin_node(this),
            zero,
        );
        (*this).select_ = RawMachineAssembler::AddNode_Node_ptr_Node_ptr(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            selectop,
            cond,
            tval,
            fval,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBranchAndUse_a6afb(this: *mut Self) -> *mut Node {
        let cond_op: *const Operator = match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kFloat64Select => MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord32Select => MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord64Select => MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond_op,
            Self::select(this),
            Node::InputAt(Self::select(this), 1),
        );
        RawMachineAssembler::Branch(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blocka(this));
        let res: *mut Node = UInt32ConditionalSelectGen::<f64>::select_combine_unittest_AddBinopUse_07ec3(
            this as *mut UInt32ConditionalSelectGen<f64>,
        );
        BufferedRawMachineAssemblerTester::<f64>::compiler_Return_Node_ptr_06f15(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_f64(this: *mut Self, lhs: u32, rhs: u32, tval: f64, fval: f64) -> f64 {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: f64 = if UInt32ConditionalSelectGen::<f64>::select_combine_unittest_Is32_const_c3813(
            this as *const UInt32ConditionalSelectGen<f64>,
        ) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) == kTwoUsesTwoBlocks && res >= tval {
            return res;
        }
        if Self::config(this) != kOneUse {
            res += bin_node_res as f64;
        }
        res
    }
}

pub static ConditionalSelectGen_u32_f32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_vtable<u32, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_vtable::<u32, f32> {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

impl ConditionalSelectGen<u32, f32> {
    #[inline]
    pub unsafe fn select_combine_unittest_dtor_d1afe(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_u32_f32_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }

    #[inline]
    pub unsafe fn select_combine_unittest_new_BufferedRawMachineAssemblerTester_f32_ref_Graph_b63a0(
        m: *mut BufferedRawMachineAssemblerTester<f32>,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_f32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<u32>::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_8021a(
        this: *mut Self,
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        Self::select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_cac7d(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<f32>::compiler_Return_Node_ptr_eca1a(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<f32>::compiler_Return_Node_ptr_eca1a(
                    Self::m(this),
                    UInt32ConditionalSelectGen::<f32>::select_combine_unittest_AddBinopUse_fc361(
                        this as *mut UInt32ConditionalSelectGen<f32>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<f32>::compiler_Return_Node_ptr_eca1a(
                    Self::m(this),
                    Self::select_combine_unittest_AddBranchAndUse_39593(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_cac7d(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt32ConditionalSelectGen::<f32>::select_combine_unittest_Is32_const_52817(
            this as *const UInt32ConditionalSelectGen<f32>,
        ) {
            RawMachineAssembler::Int32Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        } else {
            RawMachineAssembler::Int64Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        };
        (*this).bin_node_ = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::binw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            lhs,
            rhs,
        );
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::cmpw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            Self::bin_node(this),
            zero,
        );
        (*this).select_ = RawMachineAssembler::AddNode_Node_ptr_Node_ptr(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            selectop,
            cond,
            tval,
            fval,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBranchAndUse_39593(this: *mut Self) -> *mut Node {
        let cond_op: *const Operator = match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kFloat64Select => MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord32Select => MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord64Select => MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond_op,
            Self::select(this),
            Node::InputAt(Self::select(this), 1),
        );
        RawMachineAssembler::Branch(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blocka(this));
        let res: *mut Node = UInt32ConditionalSelectGen::<f32>::select_combine_unittest_AddBinopUse_fc361(
            this as *mut UInt32ConditionalSelectGen<f32>,
        );
        BufferedRawMachineAssemblerTester::<f32>::compiler_Return_Node_ptr_eca1a(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: u32, rhs: u32, tval: f32, fval: f32) -> f32 {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: f32 = if UInt32ConditionalSelectGen::<f32>::select_combine_unittest_Is32_const_52817(
            this as *const UInt32ConditionalSelectGen<f32>,
        ) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) == kTwoUsesTwoBlocks && res >= tval {
            return res;
        }
        if Self::config(this) != kOneUse {
            res += bin_node_res as f32;
        }
        res
    }
}

pub static ConditionalSelectGen_u32_u32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_vtable<u32, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_vtable::<u32, u32> {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

impl ConditionalSelectGen<u32, u32> {
    #[inline]
    pub unsafe fn select_combine_unittest_dtor_ac3ad(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_u32_u32_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }

    #[inline]
    pub unsafe fn select_combine_unittest_new_BufferedRawMachineAssemblerTester_u32_ref_Graph_03733(
        m: *mut BufferedRawMachineAssemblerTester<u32>,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<u32>::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_ef673(
        this: *mut Self,
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        Self::select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_86284(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<u32>::compiler_Return_Node_ptr_36856(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<u32>::compiler_Return_Node_ptr_36856(
                    Self::m(this),
                    UInt32ConditionalSelectGen::<u32>::select_combine_unittest_AddBinopUse_b92c2(
                        this as *mut UInt32ConditionalSelectGen<u32>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<u32>::compiler_Return_Node_ptr_36856(
                    Self::m(this),
                    Self::select_combine_unittest_AddBranchAndUse_c2751(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_86284(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt32ConditionalSelectGen::<u32>::select_combine_unittest_Is32_const_1bb2e(
            this as *const UInt32ConditionalSelectGen<u32>,
        ) {
            RawMachineAssembler::Int32Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        } else {
            RawMachineAssembler::Int64Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        };
        (*this).bin_node_ = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::binw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            lhs,
            rhs,
        );
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::cmpw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            Self::bin_node(this),
            zero,
        );
        (*this).select_ = RawMachineAssembler::AddNode_Node_ptr_Node_ptr(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            selectop,
            cond,
            tval,
            fval,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBranchAndUse_c2751(this: *mut Self) -> *mut Node {
        let cond_op: *const Operator = match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kFloat64Select => MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord32Select => MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord64Select => MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond_op,
            Self::select(this),
            Node::InputAt(Self::select(this), 1),
        );
        RawMachineAssembler::Branch(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blocka(this));
        let res: *mut Node = UInt32ConditionalSelectGen::<u32>::select_combine_unittest_AddBinopUse_b92c2(
            this as *mut UInt32ConditionalSelectGen<u32>,
        );
        BufferedRawMachineAssemblerTester::<u32>::compiler_Return_Node_ptr_36856(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_u32(this: *mut Self, lhs: u32, rhs: u32, tval: u32, fval: u32) -> u32 {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: u32 = if UInt32ConditionalSelectGen::<u32>::select_combine_unittest_Is32_const_1bb2e(
            this as *const UInt32ConditionalSelectGen<u32>,
        ) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) == kTwoUsesTwoBlocks && res >= tval {
            return res;
        }
        if Self::config(this) != kOneUse {
            res = res.wrapping_add(bin_node_res);
        }
        res
    }
}

pub static ConditionalSelectGen_u32_usize_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_vtable<u32, usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_vtable::<u32, usize> {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

impl ConditionalSelectGen<u32, usize> {
    #[inline]
    pub unsafe fn select_combine_unittest_dtor_3fb26(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_u32_usize_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }

    #[inline]
    pub unsafe fn select_combine_unittest_new_BufferedRawMachineAssemblerTester_usize_ref_Gra_b72f7(
        m: *mut BufferedRawMachineAssemblerTester<usize>,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_usize_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<u32>::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_6a419(
        this: *mut Self,
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        Self::select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_14508(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<usize>::compiler_Return_Node_ptr_a2816(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<usize>::compiler_Return_Node_ptr_a2816(
                    Self::m(this),
                    UInt32ConditionalSelectGen::<usize>::select_combine_unittest_AddBinopUse_23cfe(
                        this as *mut UInt32ConditionalSelectGen<usize>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<usize>::compiler_Return_Node_ptr_a2816(
                    Self::m(this),
                    Self::select_combine_unittest_AddBranchAndUse_a365c(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_14508(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt32ConditionalSelectGen::<usize>::select_combine_unittest_Is32_const_4a4e2(
            this as *const UInt32ConditionalSelectGen<usize>,
        ) {
            RawMachineAssembler::Int32Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        } else {
            RawMachineAssembler::Int64Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        };
        (*this).bin_node_ = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::binw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            lhs,
            rhs,
        );
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::cmpw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            Self::bin_node(this),
            zero,
        );
        (*this).select_ = RawMachineAssembler::AddNode_Node_ptr_Node_ptr(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            selectop,
            cond,
            tval,
            fval,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBranchAndUse_a365c(this: *mut Self) -> *mut Node {
        let cond_op: *const Operator = match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kFloat64Select => MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord32Select => MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord64Select => MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond_op,
            Self::select(this),
            Node::InputAt(Self::select(this), 1),
        );
        RawMachineAssembler::Branch(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blocka(this));
        let res: *mut Node = UInt32ConditionalSelectGen::<usize>::select_combine_unittest_AddBinopUse_23cfe(
            this as *mut UInt32ConditionalSelectGen<usize>,
        );
        BufferedRawMachineAssemblerTester::<usize>::compiler_Return_Node_ptr_a2816(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_u32_u32_usize_usize(this: *mut Self, lhs: u32, rhs: u32, tval: usize, fval: usize) -> usize {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: usize = if UInt32ConditionalSelectGen::<usize>::select_combine_unittest_Is32_const_4a4e2(
            this as *const UInt32ConditionalSelectGen<usize>,
        ) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) == kTwoUsesTwoBlocks && res >= tval {
            return res;
        }
        if Self::config(this) != kOneUse {
            res = res.wrapping_add(bin_node_res as usize);
        }
        res
    }
}

pub static ConditionalSelectGen_usize_f64_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_vtable<usize, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_vtable::<usize, f64> {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

impl ConditionalSelectGen<usize, f64> {
    #[inline]
    pub unsafe fn select_combine_unittest_dtor_aea91(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_usize_f64_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }

    #[inline]
    pub unsafe fn select_combine_unittest_new_BufferedRawMachineAssemblerTester_f64_ref_Graph_4278a(
        m: *mut BufferedRawMachineAssemblerTester<f64>,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_f64_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<usize>::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_538d2(
        this: *mut Self,
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        Self::select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_e5606(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<f64>::compiler_Return_Node_ptr_06f15(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<f64>::compiler_Return_Node_ptr_06f15(
                    Self::m(this),
                    UInt64ConditionalSelectGen::<f64>::select_combine_unittest_AddBinopUse_57b37(
                        this as *mut UInt64ConditionalSelectGen<f64>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<f64>::compiler_Return_Node_ptr_06f15(
                    Self::m(this),
                    Self::select_combine_unittest_AddBranchAndUse_f75a8(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_e5606(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt64ConditionalSelectGen::<f64>::select_combine_unittest_Is32_const_5acda(
            this as *const UInt64ConditionalSelectGen<f64>,
        ) {
            RawMachineAssembler::Int32Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        } else {
            RawMachineAssembler::Int64Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        };
        (*this).bin_node_ = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::binw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            lhs,
            rhs,
        );
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::cmpw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            Self::bin_node(this),
            zero,
        );
        (*this).select_ = RawMachineAssembler::AddNode_Node_ptr_Node_ptr(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            selectop,
            cond,
            tval,
            fval,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBranchAndUse_f75a8(this: *mut Self) -> *mut Node {
        let cond_op: *const Operator = match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kFloat64Select => MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord32Select => MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord64Select => MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond_op,
            Self::select(this),
            Node::InputAt(Self::select(this), 1),
        );
        RawMachineAssembler::Branch(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blocka(this));
        let res: *mut Node = UInt64ConditionalSelectGen::<f64>::select_combine_unittest_AddBinopUse_57b37(
            this as *mut UInt64ConditionalSelectGen<f64>,
        );
        BufferedRawMachineAssemblerTester::<f64>::compiler_Return_Node_ptr_06f15(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_usize_usize_f64_f64(this: *mut Self, lhs: usize, rhs: usize, tval: f64, fval: f64) -> f64 {
        let bin_node_res = (*Self::binw(this)).eval_usize(lhs, rhs);
        let mut res: f64 = if UInt64ConditionalSelectGen::<f64>::select_combine_unittest_Is32_const_5acda(
            this as *const UInt64ConditionalSelectGen<f64>,
        ) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) == kTwoUsesTwoBlocks && res >= tval {
            return res;
        }
        if Self::config(this) != kOneUse {
            res += bin_node_res as f64;
        }
        res
    }
}

pub static ConditionalSelectGen_usize_f32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_vtable<usize, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_vtable::<usize, f32> {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

impl ConditionalSelectGen<usize, f32> {
    #[inline]
    pub unsafe fn select_combine_unittest_dtor_3d9b7(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_usize_f32_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }

    #[inline]
    pub unsafe fn select_combine_unittest_new_BufferedRawMachineAssemblerTester_f32_ref_Graph_78567(
        m: *mut BufferedRawMachineAssemblerTester<f32>,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_f32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<usize>::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_8c86a(
        this: *mut Self,
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        Self::select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_5d04a(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<f32>::compiler_Return_Node_ptr_eca1a(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<f32>::compiler_Return_Node_ptr_eca1a(
                    Self::m(this),
                    UInt64ConditionalSelectGen::<f32>::select_combine_unittest_AddBinopUse_49d01(
                        this as *mut UInt64ConditionalSelectGen<f32>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<f32>::compiler_Return_Node_ptr_eca1a(
                    Self::m(this),
                    Self::select_combine_unittest_AddBranchAndUse_b7f55(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_5d04a(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt64ConditionalSelectGen::<f32>::select_combine_unittest_Is32_const_e9391(
            this as *const UInt64ConditionalSelectGen<f32>,
        ) {
            RawMachineAssembler::Int32Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        } else {
            RawMachineAssembler::Int64Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        };
        (*this).bin_node_ = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::binw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            lhs,
            rhs,
        );
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::cmpw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            Self::bin_node(this),
            zero,
        );
        (*this).select_ = RawMachineAssembler::AddNode_Node_ptr_Node_ptr(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            selectop,
            cond,
            tval,
            fval,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBranchAndUse_b7f55(this: *mut Self) -> *mut Node {
        let cond_op: *const Operator = match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kFloat64Select => MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord32Select => MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord64Select => MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond_op,
            Self::select(this),
            Node::InputAt(Self::select(this), 1),
        );
        RawMachineAssembler::Branch(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blocka(this));
        let res: *mut Node = UInt64ConditionalSelectGen::<f32>::select_combine_unittest_AddBinopUse_49d01(
            this as *mut UInt64ConditionalSelectGen<f32>,
        );
        BufferedRawMachineAssemblerTester::<f32>::compiler_Return_Node_ptr_eca1a(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_usize_usize_f32_f32(this: *mut Self, lhs: usize, rhs: usize, tval: f32, fval: f32) -> f32 {
        let bin_node_res = (*Self::binw(this)).eval_usize(lhs, rhs);
        let mut res: f32 = if UInt64ConditionalSelectGen::<f32>::select_combine_unittest_Is32_const_e9391(
            this as *const UInt64ConditionalSelectGen<f32>,
        ) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) == kTwoUsesTwoBlocks && res >= tval {
            return res;
        }
        if Self::config(this) != kOneUse {
            res += bin_node_res as f32;
        }
        res
    }
}

pub static ConditionalSelectGen_usize_u32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_vtable<usize, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_vtable::<usize, u32> {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

impl ConditionalSelectGen<usize, u32> {
    #[inline]
    pub unsafe fn select_combine_unittest_dtor_541e6(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_usize_u32_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }

    #[inline]
    pub unsafe fn select_combine_unittest_new_BufferedRawMachineAssemblerTester_u32_ref_Graph_f0331(
        m: *mut BufferedRawMachineAssemblerTester<u32>,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<usize>::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_fb467(
        this: *mut Self,
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        Self::select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_7f79d(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<u32>::compiler_Return_Node_ptr_36856(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<u32>::compiler_Return_Node_ptr_36856(
                    Self::m(this),
                    UInt64ConditionalSelectGen::<u32>::select_combine_unittest_AddBinopUse_6bc97(
                        this as *mut UInt64ConditionalSelectGen<u32>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<u32>::compiler_Return_Node_ptr_36856(
                    Self::m(this),
                    Self::select_combine_unittest_AddBranchAndUse_61566(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_7f79d(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt64ConditionalSelectGen::<u32>::select_combine_unittest_Is32_const_383b6(
            this as *const UInt64ConditionalSelectGen<u32>,
        ) {
            RawMachineAssembler::Int32Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        } else {
            RawMachineAssembler::Int64Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        };
        (*this).bin_node_ = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::binw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            lhs,
            rhs,
        );
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::cmpw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            Self::bin_node(this),
            zero,
        );
        (*this).select_ = RawMachineAssembler::AddNode_Node_ptr_Node_ptr(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            selectop,
            cond,
            tval,
            fval,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBranchAndUse_61566(this: *mut Self) -> *mut Node {
        let cond_op: *const Operator = match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kFloat64Select => MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord32Select => MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord64Select => MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond_op,
            Self::select(this),
            Node::InputAt(Self::select(this), 1),
        );
        RawMachineAssembler::Branch(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blocka(this));
        let res: *mut Node = UInt64ConditionalSelectGen::<u32>::select_combine_unittest_AddBinopUse_6bc97(
            this as *mut UInt64ConditionalSelectGen<u32>,
        );
        BufferedRawMachineAssemblerTester::<u32>::compiler_Return_Node_ptr_36856(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_usize_usize_u32_u32(this: *mut Self, lhs: usize, rhs: usize, tval: u32, fval: u32) -> u32 {
        let bin_node_res = (*Self::binw(this)).eval_usize(lhs, rhs);
        let mut res: u32 = if UInt64ConditionalSelectGen::<u32>::select_combine_unittest_Is32_const_383b6(
            this as *const UInt64ConditionalSelectGen<u32>,
        ) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) == kTwoUsesTwoBlocks && res >= tval {
            return res;
        }
        if Self::config(this) != kOneUse {
            res = res.wrapping_add(bin_node_res as u32);
        }
        res
    }
}

pub static ConditionalSelectGen_usize_usize_VTABLE: rt::Const<
    (rt::VTable<ConditionalSelectGen_vtable<usize, usize>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConditionalSelectGen_vtable::<usize, usize> {
        AddBinopUse: |p0| rt::pure_virtual(),
        Is32: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl ConditionalSelectGen<usize, usize> {
    #[inline]
    pub unsafe fn select_combine_unittest_dtor_0cc01(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_usize_usize_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }

    #[inline]
    pub unsafe fn select_combine_unittest_new_BufferedRawMachineAssemblerTester_usize_ref_Gra_84916(
        m: *mut BufferedRawMachineAssemblerTester<usize>,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_usize_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<usize>::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_ced46(
        this: *mut Self,
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        Self::select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_8d891(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<usize>::compiler_Return_Node_ptr_a2816(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<usize>::compiler_Return_Node_ptr_a2816(
                    Self::m(this),
                    UInt64ConditionalSelectGen::<usize>::select_combine_unittest_AddBinopUse_792f8(
                        this as *mut UInt64ConditionalSelectGen<usize>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<usize>::compiler_Return_Node_ptr_a2816(
                    Self::m(this),
                    Self::select_combine_unittest_AddBranchAndUse_dac3b(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn select_combine_unittest_CompareAndSelect_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_8d891(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt64ConditionalSelectGen::<usize>::select_combine_unittest_Is32_const_4d71a(
            this as *const UInt64ConditionalSelectGen<usize>,
        ) {
            RawMachineAssembler::Int32Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        } else {
            RawMachineAssembler::Int64Constant(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, 0)
        };
        (*this).bin_node_ = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::binw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            lhs,
            rhs,
        );
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            (*Self::cmpw(this))
                .op(RawMachineAssembler::machine(&raw mut (*Self::m(this)).base.base_RawMachineAssembler)),
            Self::bin_node(this),
            zero,
        );
        (*this).select_ = RawMachineAssembler::AddNode_Node_ptr_Node_ptr(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            selectop,
            cond,
            tval,
            fval,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBranchAndUse_dac3b(this: *mut Self) -> *mut Node {
        let cond_op: *const Operator = match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kFloat64Select => MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord32Select => MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            IrOpcode::kWord64Select => MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            )),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        let cond = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond_op,
            Self::select(this),
            Node::InputAt(Self::select(this), 1),
        );
        RawMachineAssembler::Branch(
            &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blocka(this));
        let res: *mut Node = UInt64ConditionalSelectGen::<usize>::select_combine_unittest_AddBinopUse_792f8(
            this as *mut UInt64ConditionalSelectGen<usize>,
        );
        BufferedRawMachineAssemblerTester::<usize>::compiler_Return_Node_ptr_a2816(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_usize_usize_usize_usize(
        this: *mut Self,
        lhs: usize,
        rhs: usize,
        tval: usize,
        fval: usize,
    ) -> usize {
        let bin_node_res = (*Self::binw(this)).eval_usize(lhs, rhs);
        let mut res: usize = if UInt64ConditionalSelectGen::<usize>::select_combine_unittest_Is32_const_4d71a(
            this as *const UInt64ConditionalSelectGen<usize>,
        ) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) == kTwoUsesTwoBlocks && res >= tval {
            return res;
        }
        if Self::config(this) != kOneUse {
            res = res.wrapping_add(bin_node_res);
        }
        res
    }
}

impl<CondType: Copy, ResultType: Copy> ConditionalSelectGen<CondType, ResultType> {
    #[inline]
    pub unsafe fn m(this: *mut Self) -> *mut BufferedRawMachineAssemblerTester<ResultType> { (*this).m_ }

    #[inline]
    pub unsafe fn config(this: *const Self) -> GraphConfig { (*this).config_ }

    #[inline]
    pub unsafe fn binw(this: *const Self) -> *const IntBinopWrapper<CondType> { &raw const (*this).binw_ }

    #[inline]
    pub unsafe fn cmpw(this: *const Self) -> *const CompareWrapper { &raw const (*this).cmpw_ }

    #[inline]
    pub unsafe fn select(this: *const Self) -> *mut Node { (*this).select_ }

    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> *mut Node { (*this).bin_node_ }

    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blocka_ }

    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blockb_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_vtable<ResultType> {
    pub AddBinopUse: unsafe fn(*mut UInt32ConditionalSelectGen<ResultType>) -> *mut Node,
    pub Is32: unsafe fn(*const UInt32ConditionalSelectGen<ResultType>) -> bool,
    pub _of: std::marker::PhantomData<ResultType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen<ResultType> {
    pub base: ConditionalSelectGen<u32, ResultType>,
    pub _of: std::marker::PhantomData<ResultType>,
}

impl rt::Destroy for UInt32ConditionalSelectGen<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt32ConditionalSelectGen<f64>) {
        UInt32ConditionalSelectGen::<f64>::select_combine_unittest_dtor_2111e(this)
    }
}

pub static UInt32ConditionalSelectGen_f64_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_vtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_vtable::<f64> {
            AddBinopUse: UInt32ConditionalSelectGen::<f64>::select_combine_unittest_AddBinopUse_07ec3,
            Is32: UInt32ConditionalSelectGen::<f64>::select_combine_unittest_Is32_const_c3813,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt32ConditionalSelectGen<f64> {
    #[inline]
    pub unsafe fn new_BufferedRawMachineAssemblerTester_f64_ref(
        p1: *mut BufferedRawMachineAssemblerTester<f64>,
        p2: GraphConfig,
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, f64>::select_combine_unittest_new_BufferedRawMachineAssemblerTester_f64_ref_Graph_9561c(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn select_combine_unittest_dtor_2111e(this: *mut Self) {
        ConditionalSelectGen::<u32, f64>::select_combine_unittest_dtor_aaa78(
            this as *mut ConditionalSelectGen<u32, f64>,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBinopUse_07ec3(this: *mut Self) -> *mut Node {
        let m = ConditionalSelectGen::<u32, f64>::m(this as *mut ConditionalSelectGen<u32, f64>);
        let bin_node = ConditionalSelectGen::<u32, f64>::bin_node(this as *const ConditionalSelectGen<u32, f64>);
        let select = ConditionalSelectGen::<u32, f64>::select(this as *const ConditionalSelectGen<u32, f64>);
        let bin_node_use: *mut Node;
        let add_op: *const Operator;
        match Node::opcode(select) {
            IrOpcode::kFloat32Select => {
                bin_node_use =
                    RawMachineAssembler::RoundUint32ToFloat32(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                bin_node_use =
                    RawMachineAssembler::ChangeUint32ToFloat64(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                bin_node_use = bin_node;
                add_op = MachineOperatorBuilder::Int32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                bin_node_use =
                    RawMachineAssembler::ChangeUint32ToUint64(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Int64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*m).base.base_RawMachineAssembler,
            add_op,
            select,
            bin_node_use,
        )
    }

    #[inline]
    pub unsafe fn select_combine_unittest_Is32_const_c3813(this: *const Self) -> bool { true }
}

impl rt::Destroy for UInt32ConditionalSelectGen<f32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt32ConditionalSelectGen<f32>) {
        UInt32ConditionalSelectGen::<f32>::select_combine_unittest_dtor_11e93(this)
    }
}

pub static UInt32ConditionalSelectGen_f32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_vtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_vtable::<f32> {
            AddBinopUse: UInt32ConditionalSelectGen::<f32>::select_combine_unittest_AddBinopUse_fc361,
            Is32: UInt32ConditionalSelectGen::<f32>::select_combine_unittest_Is32_const_52817,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt32ConditionalSelectGen<f32> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<f32>,
        p2: GraphConfig,
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, f32>::select_combine_unittest_new_BufferedRawMachineAssemblerTester_f32_ref_Graph_b63a0(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn select_combine_unittest_dtor_11e93(this: *mut Self) {
        ConditionalSelectGen::<u32, f32>::select_combine_unittest_dtor_d1afe(
            this as *mut ConditionalSelectGen<u32, f32>,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBinopUse_fc361(this: *mut Self) -> *mut Node {
        let m = ConditionalSelectGen::<u32, f32>::m(this as *mut ConditionalSelectGen<u32, f32>);
        let bin_node = ConditionalSelectGen::<u32, f32>::bin_node(this as *const ConditionalSelectGen<u32, f32>);
        let select = ConditionalSelectGen::<u32, f32>::select(this as *const ConditionalSelectGen<u32, f32>);
        let bin_node_use: *mut Node;
        let add_op: *const Operator;
        match Node::opcode(select) {
            IrOpcode::kFloat32Select => {
                bin_node_use =
                    RawMachineAssembler::RoundUint32ToFloat32(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                bin_node_use =
                    RawMachineAssembler::ChangeUint32ToFloat64(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                bin_node_use = bin_node;
                add_op = MachineOperatorBuilder::Int32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                bin_node_use =
                    RawMachineAssembler::ChangeUint32ToUint64(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Int64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*m).base.base_RawMachineAssembler,
            add_op,
            select,
            bin_node_use,
        )
    }

    #[inline]
    pub unsafe fn select_combine_unittest_Is32_const_52817(this: *const Self) -> bool { true }
}

impl rt::Destroy for UInt32ConditionalSelectGen<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt32ConditionalSelectGen<u32>) {
        UInt32ConditionalSelectGen::<u32>::select_combine_unittest_dtor_adc9d(this)
    }
}

pub static UInt32ConditionalSelectGen_u32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_vtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_vtable::<u32> {
            AddBinopUse: UInt32ConditionalSelectGen::<u32>::select_combine_unittest_AddBinopUse_b92c2,
            Is32: UInt32ConditionalSelectGen::<u32>::select_combine_unittest_Is32_const_1bb2e,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt32ConditionalSelectGen<u32> {
    #[inline]
    pub unsafe fn new_BufferedRawMachineAssemblerTester_u32_ref(
        p1: *mut BufferedRawMachineAssemblerTester<u32>,
        p2: GraphConfig,
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, u32>::select_combine_unittest_new_BufferedRawMachineAssemblerTester_u32_ref_Graph_03733(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_u32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn select_combine_unittest_dtor_adc9d(this: *mut Self) {
        ConditionalSelectGen::<u32, u32>::select_combine_unittest_dtor_ac3ad(
            this as *mut ConditionalSelectGen<u32, u32>,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBinopUse_b92c2(this: *mut Self) -> *mut Node {
        let m = ConditionalSelectGen::<u32, u32>::m(this as *mut ConditionalSelectGen<u32, u32>);
        let bin_node = ConditionalSelectGen::<u32, u32>::bin_node(this as *const ConditionalSelectGen<u32, u32>);
        let select = ConditionalSelectGen::<u32, u32>::select(this as *const ConditionalSelectGen<u32, u32>);
        let bin_node_use: *mut Node;
        let add_op: *const Operator;
        match Node::opcode(select) {
            IrOpcode::kFloat32Select => {
                bin_node_use =
                    RawMachineAssembler::RoundUint32ToFloat32(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                bin_node_use =
                    RawMachineAssembler::ChangeUint32ToFloat64(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                bin_node_use = bin_node;
                add_op = MachineOperatorBuilder::Int32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                bin_node_use =
                    RawMachineAssembler::ChangeUint32ToUint64(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Int64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*m).base.base_RawMachineAssembler,
            add_op,
            select,
            bin_node_use,
        )
    }

    #[inline]
    pub unsafe fn select_combine_unittest_Is32_const_1bb2e(this: *const Self) -> bool { true }
}

impl rt::Destroy for UInt32ConditionalSelectGen<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt32ConditionalSelectGen<usize>) {
        UInt32ConditionalSelectGen::<usize>::select_combine_unittest_dtor_de318(this)
    }
}

pub static UInt32ConditionalSelectGen_usize_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_vtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_vtable::<usize> {
            AddBinopUse: UInt32ConditionalSelectGen::<usize>::select_combine_unittest_AddBinopUse_23cfe,
            Is32: UInt32ConditionalSelectGen::<usize>::select_combine_unittest_Is32_const_4a4e2,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt32ConditionalSelectGen<usize> {
    #[inline]
    pub unsafe fn new_BufferedRawMachineAssemblerTester_usize_ref(
        p1: *mut BufferedRawMachineAssemblerTester<usize>,
        p2: GraphConfig,
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, usize>::select_combine_unittest_new_BufferedRawMachineAssemblerTester_usize_ref_Gra_b72f7(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_usize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn select_combine_unittest_dtor_de318(this: *mut Self) {
        ConditionalSelectGen::<u32, usize>::select_combine_unittest_dtor_3fb26(
            this as *mut ConditionalSelectGen<u32, usize>,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBinopUse_23cfe(this: *mut Self) -> *mut Node {
        let m = ConditionalSelectGen::<u32, usize>::m(this as *mut ConditionalSelectGen<u32, usize>);
        let bin_node = ConditionalSelectGen::<u32, usize>::bin_node(this as *const ConditionalSelectGen<u32, usize>);
        let select = ConditionalSelectGen::<u32, usize>::select(this as *const ConditionalSelectGen<u32, usize>);
        let bin_node_use: *mut Node;
        let add_op: *const Operator;
        match Node::opcode(select) {
            IrOpcode::kFloat32Select => {
                bin_node_use =
                    RawMachineAssembler::RoundUint32ToFloat32(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                bin_node_use =
                    RawMachineAssembler::ChangeUint32ToFloat64(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                bin_node_use = bin_node;
                add_op = MachineOperatorBuilder::Int32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                bin_node_use =
                    RawMachineAssembler::ChangeUint32ToUint64(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Int64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*m).base.base_RawMachineAssembler,
            add_op,
            select,
            bin_node_use,
        )
    }

    #[inline]
    pub unsafe fn select_combine_unittest_Is32_const_4a4e2(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_vtable<ResultType> {
    pub AddBinopUse: unsafe fn(*mut UInt64ConditionalSelectGen<ResultType>) -> *mut Node,
    pub Is32: unsafe fn(*const UInt64ConditionalSelectGen<ResultType>) -> bool,
    pub _of: std::marker::PhantomData<ResultType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen<ResultType> {
    pub base: ConditionalSelectGen<usize, ResultType>,
    pub _of: std::marker::PhantomData<ResultType>,
}

impl rt::Destroy for UInt64ConditionalSelectGen<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt64ConditionalSelectGen<f64>) {
        UInt64ConditionalSelectGen::<f64>::select_combine_unittest_dtor_e6c47(this)
    }
}

pub static UInt64ConditionalSelectGen_f64_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_vtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_vtable::<f64> {
            AddBinopUse: UInt64ConditionalSelectGen::<f64>::select_combine_unittest_AddBinopUse_57b37,
            Is32: UInt64ConditionalSelectGen::<f64>::select_combine_unittest_Is32_const_5acda,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt64ConditionalSelectGen<f64> {
    #[inline]
    pub unsafe fn new_BufferedRawMachineAssemblerTester_f64_ref(
        p1: *mut BufferedRawMachineAssemblerTester<f64>,
        p2: GraphConfig,
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, f64>::select_combine_unittest_new_BufferedRawMachineAssemblerTester_f64_ref_Graph_4278a(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn select_combine_unittest_dtor_e6c47(this: *mut Self) {
        ConditionalSelectGen::<usize, f64>::select_combine_unittest_dtor_aea91(
            this as *mut ConditionalSelectGen<usize, f64>,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBinopUse_57b37(this: *mut Self) -> *mut Node {
        let m = ConditionalSelectGen::<usize, f64>::m(this as *mut ConditionalSelectGen<usize, f64>);
        let bin_node = ConditionalSelectGen::<usize, f64>::bin_node(this as *const ConditionalSelectGen<usize, f64>);
        let select = ConditionalSelectGen::<usize, f64>::select(this as *const ConditionalSelectGen<usize, f64>);
        let bin_node_use: *mut Node;
        let add_op: *const Operator;
        match Node::opcode(select) {
            IrOpcode::kFloat32Select => {
                bin_node_use =
                    RawMachineAssembler::RoundUint64ToFloat32(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                bin_node_use =
                    RawMachineAssembler::RoundUint64ToFloat64(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                bin_node_use =
                    RawMachineAssembler::TruncateInt64ToInt32(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Int32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                bin_node_use = bin_node;
                add_op = MachineOperatorBuilder::Int64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*m).base.base_RawMachineAssembler,
            add_op,
            select,
            bin_node_use,
        )
    }

    #[inline]
    pub unsafe fn select_combine_unittest_Is32_const_5acda(this: *const Self) -> bool { false }
}

impl rt::Destroy for UInt64ConditionalSelectGen<f32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt64ConditionalSelectGen<f32>) {
        UInt64ConditionalSelectGen::<f32>::select_combine_unittest_dtor_552af(this)
    }
}

pub static UInt64ConditionalSelectGen_f32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_vtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_vtable::<f32> {
            AddBinopUse: UInt64ConditionalSelectGen::<f32>::select_combine_unittest_AddBinopUse_49d01,
            Is32: UInt64ConditionalSelectGen::<f32>::select_combine_unittest_Is32_const_e9391,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt64ConditionalSelectGen<f32> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<f32>,
        p2: GraphConfig,
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, f32>::select_combine_unittest_new_BufferedRawMachineAssemblerTester_f32_ref_Graph_78567(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn select_combine_unittest_dtor_552af(this: *mut Self) {
        ConditionalSelectGen::<usize, f32>::select_combine_unittest_dtor_3d9b7(
            this as *mut ConditionalSelectGen<usize, f32>,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBinopUse_49d01(this: *mut Self) -> *mut Node {
        let m = ConditionalSelectGen::<usize, f32>::m(this as *mut ConditionalSelectGen<usize, f32>);
        let bin_node = ConditionalSelectGen::<usize, f32>::bin_node(this as *const ConditionalSelectGen<usize, f32>);
        let select = ConditionalSelectGen::<usize, f32>::select(this as *const ConditionalSelectGen<usize, f32>);
        let bin_node_use: *mut Node;
        let add_op: *const Operator;
        match Node::opcode(select) {
            IrOpcode::kFloat32Select => {
                bin_node_use =
                    RawMachineAssembler::RoundUint64ToFloat32(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                bin_node_use =
                    RawMachineAssembler::RoundUint64ToFloat64(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                bin_node_use =
                    RawMachineAssembler::TruncateInt64ToInt32(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Int32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                bin_node_use = bin_node;
                add_op = MachineOperatorBuilder::Int64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*m).base.base_RawMachineAssembler,
            add_op,
            select,
            bin_node_use,
        )
    }

    #[inline]
    pub unsafe fn select_combine_unittest_Is32_const_e9391(this: *const Self) -> bool { false }
}

impl rt::Destroy for UInt64ConditionalSelectGen<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt64ConditionalSelectGen<u32>) {
        UInt64ConditionalSelectGen::<u32>::select_combine_unittest_dtor_3d23b(this)
    }
}

pub static UInt64ConditionalSelectGen_u32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_vtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_vtable::<u32> {
            AddBinopUse: UInt64ConditionalSelectGen::<u32>::select_combine_unittest_AddBinopUse_6bc97,
            Is32: UInt64ConditionalSelectGen::<u32>::select_combine_unittest_Is32_const_383b6,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt64ConditionalSelectGen<u32> {
    #[inline]
    pub unsafe fn new_BufferedRawMachineAssemblerTester_u32_ref(
        p1: *mut BufferedRawMachineAssemblerTester<u32>,
        p2: GraphConfig,
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, u32>::select_combine_unittest_new_BufferedRawMachineAssemblerTester_u32_ref_Graph_f0331(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_u32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn select_combine_unittest_dtor_3d23b(this: *mut Self) {
        ConditionalSelectGen::<usize, u32>::select_combine_unittest_dtor_541e6(
            this as *mut ConditionalSelectGen<usize, u32>,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBinopUse_6bc97(this: *mut Self) -> *mut Node {
        let m = ConditionalSelectGen::<usize, u32>::m(this as *mut ConditionalSelectGen<usize, u32>);
        let bin_node = ConditionalSelectGen::<usize, u32>::bin_node(this as *const ConditionalSelectGen<usize, u32>);
        let select = ConditionalSelectGen::<usize, u32>::select(this as *const ConditionalSelectGen<usize, u32>);
        let bin_node_use: *mut Node;
        let add_op: *const Operator;
        match Node::opcode(select) {
            IrOpcode::kFloat32Select => {
                bin_node_use =
                    RawMachineAssembler::RoundUint64ToFloat32(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                bin_node_use =
                    RawMachineAssembler::RoundUint64ToFloat64(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                bin_node_use =
                    RawMachineAssembler::TruncateInt64ToInt32(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Int32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                bin_node_use = bin_node;
                add_op = MachineOperatorBuilder::Int64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*m).base.base_RawMachineAssembler,
            add_op,
            select,
            bin_node_use,
        )
    }

    #[inline]
    pub unsafe fn select_combine_unittest_Is32_const_383b6(this: *const Self) -> bool { false }
}

impl rt::Destroy for UInt64ConditionalSelectGen<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt64ConditionalSelectGen<usize>) {
        UInt64ConditionalSelectGen::<usize>::select_combine_unittest_dtor_46a1c(this)
    }
}

pub static UInt64ConditionalSelectGen_usize_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_vtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_vtable::<usize> {
            AddBinopUse: UInt64ConditionalSelectGen::<usize>::select_combine_unittest_AddBinopUse_792f8,
            Is32: UInt64ConditionalSelectGen::<usize>::select_combine_unittest_Is32_const_4d71a,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt64ConditionalSelectGen<usize> {
    #[inline]
    pub unsafe fn new_BufferedRawMachineAssemblerTester_usize_ref(
        p1: *mut BufferedRawMachineAssemblerTester<usize>,
        p2: GraphConfig,
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, usize>::select_combine_unittest_new_BufferedRawMachineAssemblerTester_usize_ref_Gra_84916(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_usize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn select_combine_unittest_dtor_46a1c(this: *mut Self) {
        ConditionalSelectGen::<usize, usize>::select_combine_unittest_dtor_0cc01(
            this as *mut ConditionalSelectGen<usize, usize>,
        );
    }

    #[inline]
    pub unsafe fn select_combine_unittest_AddBinopUse_792f8(this: *mut Self) -> *mut Node {
        let m = ConditionalSelectGen::<usize, usize>::m(this as *mut ConditionalSelectGen<usize, usize>);
        let bin_node =
            ConditionalSelectGen::<usize, usize>::bin_node(this as *const ConditionalSelectGen<usize, usize>);
        let select = ConditionalSelectGen::<usize, usize>::select(this as *const ConditionalSelectGen<usize, usize>);
        let bin_node_use: *mut Node;
        let add_op: *const Operator;
        match Node::opcode(select) {
            IrOpcode::kFloat32Select => {
                bin_node_use =
                    RawMachineAssembler::RoundUint64ToFloat32(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                bin_node_use =
                    RawMachineAssembler::RoundUint64ToFloat64(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Float64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                bin_node_use =
                    RawMachineAssembler::TruncateInt64ToInt32(&raw mut (*m).base.base_RawMachineAssembler, bin_node);
                add_op = MachineOperatorBuilder::Int32Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                bin_node_use = bin_node;
                add_op = MachineOperatorBuilder::Int64Add(RawMachineAssembler::machine(
                    &raw mut (*m).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            &raw mut (*m).base.base_RawMachineAssembler,
            add_op,
            select,
            bin_node_use,
        )
    }

    #[inline]
    pub unsafe fn select_combine_unittest_Is32_const_4d71a(this: *const Self) -> bool { false }
}

pub static int32_cmp_opcodes: rt::Const<[IrOpcode_Value; 5]> = rt::Const::new([
    IrOpcode::kWord32Equal,
    IrOpcode::kInt32LessThan,
    IrOpcode::kInt32LessThanOrEqual,
    IrOpcode::kUint32LessThan,
    IrOpcode::kUint32LessThanOrEqual,
]);

pub static int32_bin_opcodes: rt::Const<[IrOpcode_Value; 6]> = rt::Const::new([
    IrOpcode::kInt32Add,
    IrOpcode::kInt32Sub,
    IrOpcode::kInt32Mul,
    IrOpcode::kWord32And,
    IrOpcode::kWord32Or,
    IrOpcode::kWord32Xor,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Word32SelectCombineInt32CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Word32SelectCombineInt32CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut SelectCombineTest_Word32SelectCombineInt32CompareZero_Test),
    pub delete: unsafe fn(*mut SelectCombineTest_Word32SelectCombineInt32CompareZero_Test),
    pub SetUp: unsafe fn(*mut SelectCombineTest_Word32SelectCombineInt32CompareZero_Test),
    pub TearDown: unsafe fn(*mut SelectCombineTest_Word32SelectCombineInt32CompareZero_Test),
    pub TestBody: unsafe fn(*mut SelectCombineTest_Word32SelectCombineInt32CompareZero_Test),
    pub Setup: unsafe fn(
        *mut SelectCombineTest_Word32SelectCombineInt32CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SelectCombineTest_Word32SelectCombineInt32CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTest_Word32SelectCombineInt32CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SelectCombineTest_Word32SelectCombineInt32CompareZero_Test_vtable {
        destroy: SelectCombineTest_Word32SelectCombineInt32CompareZero_Test::dtor,
        delete: |p0| unsafe {
            SelectCombineTest_Word32SelectCombineInt32CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SelectCombineTest_Word32SelectCombineInt32CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SelectCombineTest_Word32SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Word32SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(features, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            features,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
        );
        let _features = rt::guard(features);
        if !MachineOperatorBuilder::Word32Select(RawMachineAssembler::machine(
            &raw mut (*features).base_RawMachineAssembler,
        ))
        .IsSupported()
        {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int32_cmp_opcodes.p()) {
                for bin in rt::values_in(int32_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<u32>);
                    BufferedRawMachineAssemblerTester::<u32>::ctor_MachineType_7130(
                        m,
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                        ),
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Int32(),
                        MachineType::Int32(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt32ConditionalSelectGen::<u32>::new_BufferedRawMachineAssemblerTester_u32_ref(
                        m, config, cmp, bin,
                    );
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 3);
                    ConditionalSelectGen::<u32, u32>::select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_ef673(&raw mut gen_.base, MachineOperatorBuilder::Word32Select(RawMachineAssembler::machine(&raw mut (*m).base.base_RawMachineAssembler)).op(), lhs, rhs, tval, fval);
                    let range_4 = ValueHelper::uint32_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint32_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let expected =
                                ConditionalSelectGen::<u32, u32>::expected_u32(&raw mut gen_.base, a, b, 2, 1);
                            let actual = BufferedRawMachineAssemblerTester::<u32>::Call_u32_u32_i32_i32(m, a, b, 2, 1);
                            let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                            rt::check!(_cmp, V8_Fatal, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static SelectCombineTest_Word32SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Word32SelectCombineInt32CompareZero_Test_test_info_() {
    *SelectCombineTest_Word32SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f0e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word32SelectCombineInt32CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                239,
            ),
            unique_ptr_8f0e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SelectCombineTest_Word32SelectCombineInt32CompareZero_Test>,
                >(TestFactoryImpl::<
                    SelectCombineTest_Word32SelectCombineInt32CompareZero_Test,
                >::internal_new_7218b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Word32SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Word64SelectCombineInt32CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Word64SelectCombineInt32CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut SelectCombineTest_Word64SelectCombineInt32CompareZero_Test),
    pub delete: unsafe fn(*mut SelectCombineTest_Word64SelectCombineInt32CompareZero_Test),
    pub SetUp: unsafe fn(*mut SelectCombineTest_Word64SelectCombineInt32CompareZero_Test),
    pub TearDown: unsafe fn(*mut SelectCombineTest_Word64SelectCombineInt32CompareZero_Test),
    pub TestBody: unsafe fn(*mut SelectCombineTest_Word64SelectCombineInt32CompareZero_Test),
    pub Setup: unsafe fn(
        *mut SelectCombineTest_Word64SelectCombineInt32CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SelectCombineTest_Word64SelectCombineInt32CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTest_Word64SelectCombineInt32CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SelectCombineTest_Word64SelectCombineInt32CompareZero_Test_vtable {
        destroy: SelectCombineTest_Word64SelectCombineInt32CompareZero_Test::dtor,
        delete: |p0| unsafe {
            SelectCombineTest_Word64SelectCombineInt32CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SelectCombineTest_Word64SelectCombineInt32CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SelectCombineTest_Word64SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Word64SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(features, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            features,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
        );
        let _features = rt::guard(features);
        if !MachineOperatorBuilder::Word64Select(RawMachineAssembler::machine(
            &raw mut (*features).base_RawMachineAssembler,
        ))
        .IsSupported()
        {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int32_cmp_opcodes.p()) {
                for bin in rt::values_in(int32_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<usize>);
                    BufferedRawMachineAssemblerTester::<usize>::ctor_MachineType_e5a9(
                        m,
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                        ),
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt32ConditionalSelectGen::<usize>::new_BufferedRawMachineAssemblerTester_usize_ref(
                        m, config, cmp, bin,
                    );
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 3);
                    ConditionalSelectGen::<u32, usize>::select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_6a419(&raw mut gen_.base, MachineOperatorBuilder::Word64Select(RawMachineAssembler::machine(&raw mut (*m).base.base_RawMachineAssembler)).op(), lhs, rhs, tval, fval);
                    let range_4 = ValueHelper::uint32_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint32_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let c: usize = 2;
                            let d: usize = 1;
                            let expected = ConditionalSelectGen::<u32, usize>::expected_u32_u32_usize_usize(
                                &raw mut gen_.base,
                                a,
                                b,
                                c,
                                d,
                            );
                            let actual =
                                BufferedRawMachineAssemblerTester::<usize>::Call_u32_u32_usize_usize(m, a, b, c, d);
                            let _cmp = CmpEQImpl_usize_usize(expected, actual);
                            rt::check!(_cmp, V8_Fatal, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static SelectCombineTest_Word64SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Word64SelectCombineInt32CompareZero_Test_test_info_() {
    *SelectCombineTest_Word64SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f1b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word64SelectCombineInt32CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                271,
            ),
            unique_ptr_0f1b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SelectCombineTest_Word64SelectCombineInt32CompareZero_Test>,
                >(TestFactoryImpl::<
                    SelectCombineTest_Word64SelectCombineInt32CompareZero_Test,
                >::internal_new_924c7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Word64SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Float32SelectCombineInt32CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Float32SelectCombineInt32CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut SelectCombineTest_Float32SelectCombineInt32CompareZero_Test),
    pub delete: unsafe fn(*mut SelectCombineTest_Float32SelectCombineInt32CompareZero_Test),
    pub SetUp: unsafe fn(*mut SelectCombineTest_Float32SelectCombineInt32CompareZero_Test),
    pub TearDown: unsafe fn(*mut SelectCombineTest_Float32SelectCombineInt32CompareZero_Test),
    pub TestBody: unsafe fn(*mut SelectCombineTest_Float32SelectCombineInt32CompareZero_Test),
    pub Setup: unsafe fn(
        *mut SelectCombineTest_Float32SelectCombineInt32CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SelectCombineTest_Float32SelectCombineInt32CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTest_Float32SelectCombineInt32CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SelectCombineTest_Float32SelectCombineInt32CompareZero_Test_vtable {
        destroy: SelectCombineTest_Float32SelectCombineInt32CompareZero_Test::dtor,
        delete: |p0| unsafe {
            SelectCombineTest_Float32SelectCombineInt32CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SelectCombineTest_Float32SelectCombineInt32CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SelectCombineTest_Float32SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Float32SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(features, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType(
            features,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
        );
        let _features = rt::guard(features);
        if !MachineOperatorBuilder::Float32Select(RawMachineAssembler::machine(
            &raw mut (*features).base_RawMachineAssembler,
        ))
        .IsSupported()
        {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int32_cmp_opcodes.p()) {
                for bin in rt::values_in(int32_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<f32>);
                    BufferedRawMachineAssemblerTester::<f32>::ctor_MachineType_223c(
                        m,
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                        ),
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Float32(),
                        MachineType::Float32(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt32ConditionalSelectGen::<f32>::new(m, config, cmp, bin);
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 3);
                    ConditionalSelectGen::<u32, f32>::select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_8021a(&raw mut gen_.base, MachineOperatorBuilder::Float32Select(RawMachineAssembler::machine(&raw mut (*m).base.base_RawMachineAssembler)).op(), lhs, rhs, tval, fval);
                    let range_4 = ValueHelper::uint32_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint32_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let expected =
                                ConditionalSelectGen::<u32, f32>::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual =
                                BufferedRawMachineAssemblerTester::<f32>::Call_u32_u32_f32_f32(m, a, b, 2.0, 1.0);
                            let _cmp = CmpEQImpl_90ae(
                                FloatCompareWrapper::<f32>::new(expected),
                                FloatCompareWrapper::<f32>::new(actual),
                            );
                            rt::check!(_cmp, V8_Fatal, c"FloatWrapper(expected) == FloatWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static SelectCombineTest_Float32SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Float32SelectCombineInt32CompareZero_Test_test_info_() {
    *SelectCombineTest_Float32SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1115);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float32SelectCombineInt32CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    305,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                305,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                305,
            ),
            unique_ptr_1115::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SelectCombineTest_Float32SelectCombineInt32CompareZero_Test>,
                >(TestFactoryImpl::<
                    SelectCombineTest_Float32SelectCombineInt32CompareZero_Test,
                >::internal_new_42a61());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Float32SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Float64SelectCombineInt32CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Float64SelectCombineInt32CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut SelectCombineTest_Float64SelectCombineInt32CompareZero_Test),
    pub delete: unsafe fn(*mut SelectCombineTest_Float64SelectCombineInt32CompareZero_Test),
    pub SetUp: unsafe fn(*mut SelectCombineTest_Float64SelectCombineInt32CompareZero_Test),
    pub TearDown: unsafe fn(*mut SelectCombineTest_Float64SelectCombineInt32CompareZero_Test),
    pub TestBody: unsafe fn(*mut SelectCombineTest_Float64SelectCombineInt32CompareZero_Test),
    pub Setup: unsafe fn(
        *mut SelectCombineTest_Float64SelectCombineInt32CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SelectCombineTest_Float64SelectCombineInt32CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTest_Float64SelectCombineInt32CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SelectCombineTest_Float64SelectCombineInt32CompareZero_Test_vtable {
        destroy: SelectCombineTest_Float64SelectCombineInt32CompareZero_Test::dtor,
        delete: |p0| unsafe {
            SelectCombineTest_Float64SelectCombineInt32CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SelectCombineTest_Float64SelectCombineInt32CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SelectCombineTest_Float64SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Float64SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(features, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType(
            features,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
        );
        let _features = rt::guard(features);
        if !MachineOperatorBuilder::Float64Select(RawMachineAssembler::machine(
            &raw mut (*features).base_RawMachineAssembler,
        ))
        .IsSupported()
        {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int32_cmp_opcodes.p()) {
                for bin in rt::values_in(int32_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<f64>);
                    BufferedRawMachineAssemblerTester::<f64>::ctor_MachineType_ed22(
                        m,
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                        ),
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Float64(),
                        MachineType::Float64(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt32ConditionalSelectGen::<f64>::new_BufferedRawMachineAssemblerTester_f64_ref(
                        m, config, cmp, bin,
                    );
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 3);
                    ConditionalSelectGen::<u32, f64>::select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_face9(&raw mut gen_.base, MachineOperatorBuilder::Float64Select(RawMachineAssembler::machine(&raw mut (*m).base.base_RawMachineAssembler)).op(), lhs, rhs, tval, fval);
                    let range_4 = ValueHelper::uint32_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint32_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let expected =
                                ConditionalSelectGen::<u32, f64>::expected_f64(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual =
                                BufferedRawMachineAssemblerTester::<f64>::Call_u32_u32_f64_f64(m, a, b, 2.0, 1.0);
                            let _cmp = CmpEQImpl_e87b(
                                FloatCompareWrapper::<f64>::new(expected),
                                FloatCompareWrapper::<f64>::new(actual),
                            );
                            rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(expected) == DoubleWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static SelectCombineTest_Float64SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Float64SelectCombineInt32CompareZero_Test_test_info_() {
    *SelectCombineTest_Float64SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e28c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float64SelectCombineInt32CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    337,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                337,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                337,
            ),
            unique_ptr_e28c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SelectCombineTest_Float64SelectCombineInt32CompareZero_Test>,
                >(TestFactoryImpl::<
                    SelectCombineTest_Float64SelectCombineInt32CompareZero_Test,
                >::internal_new_b04e3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Float64SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static int64_bin_opcodes: rt::Const<[IrOpcode_Value; 6]> = rt::Const::new([
    IrOpcode::kInt64Add,
    IrOpcode::kInt64Sub,
    IrOpcode::kInt64Mul,
    IrOpcode::kWord64And,
    IrOpcode::kWord64Or,
    IrOpcode::kWord64Xor,
]);

pub static int64_cmp_opcodes: rt::Const<[IrOpcode_Value; 5]> = rt::Const::new([
    IrOpcode::kWord64Equal,
    IrOpcode::kInt64LessThan,
    IrOpcode::kInt64LessThanOrEqual,
    IrOpcode::kUint64LessThan,
    IrOpcode::kUint64LessThanOrEqual,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Word32SelectCombineInt64CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Word32SelectCombineInt64CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut SelectCombineTest_Word32SelectCombineInt64CompareZero_Test),
    pub delete: unsafe fn(*mut SelectCombineTest_Word32SelectCombineInt64CompareZero_Test),
    pub SetUp: unsafe fn(*mut SelectCombineTest_Word32SelectCombineInt64CompareZero_Test),
    pub TearDown: unsafe fn(*mut SelectCombineTest_Word32SelectCombineInt64CompareZero_Test),
    pub TestBody: unsafe fn(*mut SelectCombineTest_Word32SelectCombineInt64CompareZero_Test),
    pub Setup: unsafe fn(
        *mut SelectCombineTest_Word32SelectCombineInt64CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SelectCombineTest_Word32SelectCombineInt64CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTest_Word32SelectCombineInt64CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SelectCombineTest_Word32SelectCombineInt64CompareZero_Test_vtable {
        destroy: SelectCombineTest_Word32SelectCombineInt64CompareZero_Test::dtor,
        delete: |p0| unsafe {
            SelectCombineTest_Word32SelectCombineInt64CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SelectCombineTest_Word32SelectCombineInt64CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SelectCombineTest_Word32SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Word32SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(features, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            features,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
        );
        let _features = rt::guard(features);
        if !MachineOperatorBuilder::Word32Select(RawMachineAssembler::machine(
            &raw mut (*features).base_RawMachineAssembler,
        ))
        .IsSupported()
        {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int64_cmp_opcodes.p()) {
                for bin in rt::values_in(int64_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<u32>);
                    BufferedRawMachineAssemblerTester::<u32>::ctor_MachineType_7130(
                        m,
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                        ),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                        MachineType::Int32(),
                        MachineType::Int32(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt64ConditionalSelectGen::<u32>::new_BufferedRawMachineAssemblerTester_u32_ref(
                        m, config, cmp, bin,
                    );
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 3);
                    ConditionalSelectGen::<usize, u32>::select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_fb467(&raw mut gen_.base, MachineOperatorBuilder::Word32Select(RawMachineAssembler::machine(&raw mut (*m).base.base_RawMachineAssembler)).op(), lhs, rhs, tval, fval);
                    let range_4 = ValueHelper::uint64_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint64_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let expected = ConditionalSelectGen::<usize, u32>::expected_usize_usize_u32_u32(
                                &raw mut gen_.base,
                                a,
                                b,
                                2,
                                1,
                            );
                            let actual =
                                BufferedRawMachineAssemblerTester::<u32>::Call_usize_usize_i32_i32(m, a, b, 2, 1);
                            let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, actual);
                            rt::check!(_cmp, V8_Fatal, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static SelectCombineTest_Word32SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Word32SelectCombineInt64CompareZero_Test_test_info_() {
    *SelectCombineTest_Word32SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eb01);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word32SelectCombineInt64CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    378,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                378,
            ),
            unique_ptr_eb01::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SelectCombineTest_Word32SelectCombineInt64CompareZero_Test>,
                >(TestFactoryImpl::<
                    SelectCombineTest_Word32SelectCombineInt64CompareZero_Test,
                >::internal_new_9641a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Word32SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Word64SelectCombineInt64CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Word64SelectCombineInt64CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut SelectCombineTest_Word64SelectCombineInt64CompareZero_Test),
    pub delete: unsafe fn(*mut SelectCombineTest_Word64SelectCombineInt64CompareZero_Test),
    pub SetUp: unsafe fn(*mut SelectCombineTest_Word64SelectCombineInt64CompareZero_Test),
    pub TearDown: unsafe fn(*mut SelectCombineTest_Word64SelectCombineInt64CompareZero_Test),
    pub TestBody: unsafe fn(*mut SelectCombineTest_Word64SelectCombineInt64CompareZero_Test),
    pub Setup: unsafe fn(
        *mut SelectCombineTest_Word64SelectCombineInt64CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SelectCombineTest_Word64SelectCombineInt64CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTest_Word64SelectCombineInt64CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SelectCombineTest_Word64SelectCombineInt64CompareZero_Test_vtable {
        destroy: SelectCombineTest_Word64SelectCombineInt64CompareZero_Test::dtor,
        delete: |p0| unsafe {
            SelectCombineTest_Word64SelectCombineInt64CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SelectCombineTest_Word64SelectCombineInt64CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SelectCombineTest_Word64SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Word64SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(features, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType(
            features,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
        );
        let _features = rt::guard(features);
        if !MachineOperatorBuilder::Word64Select(RawMachineAssembler::machine(
            &raw mut (*features).base_RawMachineAssembler,
        ))
        .IsSupported()
        {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int64_cmp_opcodes.p()) {
                for bin in rt::values_in(int64_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<usize>);
                    BufferedRawMachineAssemblerTester::<usize>::ctor_MachineType_e5a9(
                        m,
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                        ),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt64ConditionalSelectGen::<usize>::new_BufferedRawMachineAssemblerTester_usize_ref(
                        m, config, cmp, bin,
                    );
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 3);
                    ConditionalSelectGen::<usize, usize>::select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_ced46(&raw mut gen_.base, MachineOperatorBuilder::Word64Select(RawMachineAssembler::machine(&raw mut (*m).base.base_RawMachineAssembler)).op(), lhs, rhs, tval, fval);
                    let range_4 = ValueHelper::uint64_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint64_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let c: usize = 2;
                            let d: usize = 1;
                            let expected = ConditionalSelectGen::<usize, usize>::expected_usize_usize_usize_usize(
                                &raw mut gen_.base,
                                a,
                                b,
                                c,
                                d,
                            );
                            let actual =
                                BufferedRawMachineAssemblerTester::<usize>::Call_usize_usize_usize_usize(m, a, b, c, d);
                            let _cmp = CmpEQImpl_usize_usize(expected, actual);
                            rt::check!(_cmp, V8_Fatal, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static SelectCombineTest_Word64SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Word64SelectCombineInt64CompareZero_Test_test_info_() {
    *SelectCombineTest_Word64SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e6b1_4e6b1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word64SelectCombineInt64CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    410,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                410,
            ),
            __Cr_unique_ptr_e6b1_4e6b1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SelectCombineTest_Word64SelectCombineInt64CompareZero_Test>,
                >(TestFactoryImpl::<
                    SelectCombineTest_Word64SelectCombineInt64CompareZero_Test,
                >::internal_new_615a6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Word64SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Float32SelectCombineInt64CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Float32SelectCombineInt64CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut SelectCombineTest_Float32SelectCombineInt64CompareZero_Test),
    pub delete: unsafe fn(*mut SelectCombineTest_Float32SelectCombineInt64CompareZero_Test),
    pub SetUp: unsafe fn(*mut SelectCombineTest_Float32SelectCombineInt64CompareZero_Test),
    pub TearDown: unsafe fn(*mut SelectCombineTest_Float32SelectCombineInt64CompareZero_Test),
    pub TestBody: unsafe fn(*mut SelectCombineTest_Float32SelectCombineInt64CompareZero_Test),
    pub Setup: unsafe fn(
        *mut SelectCombineTest_Float32SelectCombineInt64CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SelectCombineTest_Float32SelectCombineInt64CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTest_Float32SelectCombineInt64CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SelectCombineTest_Float32SelectCombineInt64CompareZero_Test_vtable {
        destroy: SelectCombineTest_Float32SelectCombineInt64CompareZero_Test::dtor,
        delete: |p0| unsafe {
            SelectCombineTest_Float32SelectCombineInt64CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SelectCombineTest_Float32SelectCombineInt64CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SelectCombineTest_Float32SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Float32SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(features, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType(
            features,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
        );
        let _features = rt::guard(features);
        if !MachineOperatorBuilder::Float32Select(RawMachineAssembler::machine(
            &raw mut (*features).base_RawMachineAssembler,
        ))
        .IsSupported()
        {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int64_cmp_opcodes.p()) {
                for bin in rt::values_in(int64_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<f32>);
                    BufferedRawMachineAssemblerTester::<f32>::ctor_MachineType_223c(
                        m,
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                        ),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                        MachineType::Float32(),
                        MachineType::Float32(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt64ConditionalSelectGen::<f32>::new(m, config, cmp, bin);
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 3);
                    ConditionalSelectGen::<usize, f32>::select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_8c86a(&raw mut gen_.base, MachineOperatorBuilder::Float32Select(RawMachineAssembler::machine(&raw mut (*m).base.base_RawMachineAssembler)).op(), lhs, rhs, tval, fval);
                    let range_4 = ValueHelper::uint64_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint64_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let expected = ConditionalSelectGen::<usize, f32>::expected_usize_usize_f32_f32(
                                &raw mut gen_.base,
                                a,
                                b,
                                2.0,
                                1.0,
                            );
                            let actual =
                                BufferedRawMachineAssemblerTester::<f32>::Call_usize_usize_f32_f32(m, a, b, 2.0, 1.0);
                            let _cmp = CmpEQImpl_90ae(
                                FloatCompareWrapper::<f32>::new(expected),
                                FloatCompareWrapper::<f32>::new(actual),
                            );
                            rt::check!(_cmp, V8_Fatal, c"FloatWrapper(expected) == FloatWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static SelectCombineTest_Float32SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Float32SelectCombineInt64CompareZero_Test_test_info_() {
    *SelectCombineTest_Float32SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e570);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float32SelectCombineInt64CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    444,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                444,
            ),
            unique_ptr_e570::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SelectCombineTest_Float32SelectCombineInt64CompareZero_Test>,
                >(TestFactoryImpl::<
                    SelectCombineTest_Float32SelectCombineInt64CompareZero_Test,
                >::internal_new_9b7e9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Float32SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Float64SelectCombineInt64CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Float64SelectCombineInt64CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut SelectCombineTest_Float64SelectCombineInt64CompareZero_Test),
    pub delete: unsafe fn(*mut SelectCombineTest_Float64SelectCombineInt64CompareZero_Test),
    pub SetUp: unsafe fn(*mut SelectCombineTest_Float64SelectCombineInt64CompareZero_Test),
    pub TearDown: unsafe fn(*mut SelectCombineTest_Float64SelectCombineInt64CompareZero_Test),
    pub TestBody: unsafe fn(*mut SelectCombineTest_Float64SelectCombineInt64CompareZero_Test),
    pub Setup: unsafe fn(
        *mut SelectCombineTest_Float64SelectCombineInt64CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SelectCombineTest_Float64SelectCombineInt64CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTest_Float64SelectCombineInt64CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SelectCombineTest_Float64SelectCombineInt64CompareZero_Test_vtable {
        destroy: SelectCombineTest_Float64SelectCombineInt64CompareZero_Test::dtor,
        delete: |p0| unsafe {
            SelectCombineTest_Float64SelectCombineInt64CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SelectCombineTest_Float64SelectCombineInt64CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SelectCombineTest_Float64SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Float64SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(features, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType(
            features,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Uint32(),
        );
        let _features = rt::guard(features);
        if !MachineOperatorBuilder::Float64Select(RawMachineAssembler::machine(
            &raw mut (*features).base_RawMachineAssembler,
        ))
        .IsSupported()
        {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int64_cmp_opcodes.p()) {
                for bin in rt::values_in(int64_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<f64>);
                    BufferedRawMachineAssemblerTester::<f64>::ctor_MachineType_ed22(
                        m,
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                        ),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                        MachineType::Float64(),
                        MachineType::Float64(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt64ConditionalSelectGen::<f64>::new_BufferedRawMachineAssemblerTester_f64_ref(
                        m, config, cmp, bin,
                    );
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 3);
                    ConditionalSelectGen::<usize, f64>::select_combine_unittest_BuildGraph_Operator_ptr_Node_ptr_Node_ptr_Node_ptr_Node_pt_538d2(&raw mut gen_.base, MachineOperatorBuilder::Float64Select(RawMachineAssembler::machine(&raw mut (*m).base.base_RawMachineAssembler)).op(), lhs, rhs, tval, fval);
                    let range_4 = ValueHelper::uint64_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint64_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let expected = ConditionalSelectGen::<usize, f64>::expected_usize_usize_f64_f64(
                                &raw mut gen_.base,
                                a,
                                b,
                                2.0,
                                1.0,
                            );
                            let actual =
                                BufferedRawMachineAssemblerTester::<f64>::Call_usize_usize_f64_f64(m, a, b, 2.0, 1.0);
                            let _cmp = CmpEQImpl_e87b(
                                FloatCompareWrapper::<f64>::new(expected),
                                FloatCompareWrapper::<f64>::new(actual),
                            );
                            rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(expected) == DoubleWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static SelectCombineTest_Float64SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Float64SelectCombineInt64CompareZero_Test_test_info_() {
    *SelectCombineTest_Float64SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e0ac);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float64SelectCombineInt64CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    476,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                476,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                476,
            ),
            unique_ptr_e0ac::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SelectCombineTest_Float64SelectCombineInt64CompareZero_Test>,
                >(TestFactoryImpl::<
                    SelectCombineTest_Float64SelectCombineInt64CompareZero_Test,
                >::internal_new_9540e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Float64SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}
