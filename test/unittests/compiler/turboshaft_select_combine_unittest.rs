// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-select-combine-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_18f0_218f0, __Cr_unique_ptr_940a_d940a, __Cr_unique_ptr_b7fd_8b7fd, make_unique_T_712,
    unique_ptr_3d16, unique_ptr_3fa8, unique_ptr_426f, unique_ptr_c9de, unique_ptr_ef2d,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitter_379c, ReducerBase};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{Operation, SelectOp, SupportedOperations, select_op_implementation};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::test_::common::value_helper::{FloatCompareWrapper, ValueHelper};
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{
    BufferedRawMachineAssemblerTester, CompareWrapper, IntBinopWrapper, TurboshaftBinop, TurboshaftComparison,
    turboshaft_binop, turboshaft_comparison,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_90ae, CmpEQImpl_e87b};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_LoadStoreSimplificationReducer;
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

pub type SelectOperator = i32;
pub mod select_operator {
    pub const kWord32: i32 = 0;
    pub const kWord64: i32 = 1;
    pub const kFloat32: i32 = 2;
    pub const kFloat64: i32 = 3;
}

pub unsafe fn SelectIsSupported(op: SelectOperator) -> bool {
    // SupportedOperations::Initialize is usually called by the Turboshaft
    // Assembler, but some tests use this function before having created an
    // Assembler, so we manually call it here to make sure that the
    // SupportedOperations list is indeed initialized.
    SupportedOperations::Initialize();
    match op {
        select_operator::kWord32 => return SupportedOperations::word32_select(),
        select_operator::kWord64 => return SupportedOperations::word64_select(),
        select_operator::kFloat32 => return SupportedOperations::float32_select(),
        select_operator::kFloat64 => return SupportedOperations::float64_select(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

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
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen<CondType, ResultType>) -> OpIndex,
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
    pub bin_node_: OpIndex,
    pub select_: OpIndex,
    pub select_op_: SelectOperator,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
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

impl ConditionalSelectGen<u32, f64> {
    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_f64_ref_Graph_a987f(
        m: *mut BufferedRawMachineAssemblerTester<f64>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_f64_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<u32>::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_e4637(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_ba013(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<f64>::turboshaft_Return_OpIndex_18d41(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<f64>::turboshaft_Return_OpIndex_18d41(
                    Self::m(this),
                    UInt32ConditionalSelectGen::<f64>::turboshaft_select_combine_unittest_AddBinopUse_0e02d(
                        this as *mut UInt32ConditionalSelectGen<f64>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<f64>::turboshaft_Return_OpIndex_18d41(
                    Self::m(this),
                    Self::turboshaft_select_combine_unittest_AddBranchAndUse_2618d(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_ba013(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt32ConditionalSelectGen::<f64>::turboshaft_select_combine_unittest_Is32_const_504a2(
            this as *const UInt32ConditionalSelectGen<f64>,
        ) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        };
        (*this).bin_node_ = (*Self::binw(this)).MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            lhs,
            rhs,
        );
        let cond = (*Self::cmpw(this))
            .MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
                &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::bin_node(this),
                zero,
            )
            .base;
        (*this).select_ = Self::MakeSelect(this, selectop, cond, tval, fval);
        (*this).select_op_ = selectop;
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBranchAndUse_2618d(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_const::<SelectOp>(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V::<WordWithBits<32>>::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_3c990(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::select(this)), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(cond_second_input));
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_57cc7(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::select(this)), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(cond_second_input));
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::select(this)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond_second_input));
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_693a8(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::select(this)), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(cond_second_input));
            }
            _ => {}
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, cond, Self::blocka(this), Self::blockb(this), branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt32ConditionalSelectGen::<f64>::turboshaft_select_combine_unittest_AddBinopUse_0e02d(
            this as *mut UInt32ConditionalSelectGen<f64>,
        );
        BufferedRawMachineAssemblerTester::<f64>::turboshaft_Return_OpIndex_18d41(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_f64(this: *mut Self, lhs: u32, rhs: u32, tval: f64, fval: f64) -> f64 {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: f64 = if UInt32ConditionalSelectGen::<f64>::turboshaft_select_combine_unittest_Is32_const_504a2(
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

impl ConditionalSelectGen<u32, f32> {
    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_f32_ref_Graph_f8c03(
        m: *mut BufferedRawMachineAssemblerTester<f32>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_f32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<u32>::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_49f44(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_50394(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<f32>::turboshaft_Return_OpIndex_cb654(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<f32>::turboshaft_Return_OpIndex_cb654(
                    Self::m(this),
                    UInt32ConditionalSelectGen::<f32>::turboshaft_select_combine_unittest_AddBinopUse_f1a74(
                        this as *mut UInt32ConditionalSelectGen<f32>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<f32>::turboshaft_Return_OpIndex_cb654(
                    Self::m(this),
                    Self::turboshaft_select_combine_unittest_AddBranchAndUse_289df(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_50394(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt32ConditionalSelectGen::<f32>::turboshaft_select_combine_unittest_Is32_const_df847(
            this as *const UInt32ConditionalSelectGen<f32>,
        ) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        };
        (*this).bin_node_ = (*Self::binw(this)).MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            lhs,
            rhs,
        );
        let cond = (*Self::cmpw(this))
            .MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
                &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::bin_node(this),
                zero,
            )
            .base;
        (*this).select_ = Self::MakeSelect(this, selectop, cond, tval, fval);
        (*this).select_op_ = selectop;
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBranchAndUse_289df(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_const::<SelectOp>(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V::<WordWithBits<32>>::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_3c990(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::select(this)), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(cond_second_input));
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_57cc7(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::select(this)), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(cond_second_input));
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::select(this)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond_second_input));
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_693a8(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::select(this)), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(cond_second_input));
            }
            _ => {}
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, cond, Self::blocka(this), Self::blockb(this), branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt32ConditionalSelectGen::<f32>::turboshaft_select_combine_unittest_AddBinopUse_f1a74(
            this as *mut UInt32ConditionalSelectGen<f32>,
        );
        BufferedRawMachineAssemblerTester::<f32>::turboshaft_Return_OpIndex_cb654(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: u32, rhs: u32, tval: f32, fval: f32) -> f32 {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: f32 = if UInt32ConditionalSelectGen::<f32>::turboshaft_select_combine_unittest_Is32_const_df847(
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

impl ConditionalSelectGen<u32, u32> {
    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_u32_ref_Graph_987c9(
        m: *mut BufferedRawMachineAssemblerTester<u32>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<u32>::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_a1c8d(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_2b1b0(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<u32>::turboshaft_Return_OpIndex_41345(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<u32>::turboshaft_Return_OpIndex_41345(
                    Self::m(this),
                    UInt32ConditionalSelectGen::<u32>::turboshaft_select_combine_unittest_AddBinopUse_17510(
                        this as *mut UInt32ConditionalSelectGen<u32>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<u32>::turboshaft_Return_OpIndex_41345(
                    Self::m(this),
                    Self::turboshaft_select_combine_unittest_AddBranchAndUse_0ee68(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_2b1b0(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt32ConditionalSelectGen::<u32>::turboshaft_select_combine_unittest_Is32_const_22130(
            this as *const UInt32ConditionalSelectGen<u32>,
        ) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        };
        (*this).bin_node_ = (*Self::binw(this)).MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            lhs,
            rhs,
        );
        let cond = (*Self::cmpw(this))
            .MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
                &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::bin_node(this),
                zero,
            )
            .base;
        (*this).select_ = Self::MakeSelect(this, selectop, cond, tval, fval);
        (*this).select_op_ = selectop;
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBranchAndUse_0ee68(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_const::<SelectOp>(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V::<WordWithBits<32>>::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_3c990(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::select(this)), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(cond_second_input));
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_57cc7(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::select(this)), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(cond_second_input));
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::select(this)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond_second_input));
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_693a8(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::select(this)), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(cond_second_input));
            }
            _ => {}
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, cond, Self::blocka(this), Self::blockb(this), branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt32ConditionalSelectGen::<u32>::turboshaft_select_combine_unittest_AddBinopUse_17510(
            this as *mut UInt32ConditionalSelectGen<u32>,
        );
        BufferedRawMachineAssemblerTester::<u32>::turboshaft_Return_OpIndex_41345(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_u32(this: *mut Self, lhs: u32, rhs: u32, tval: u32, fval: u32) -> u32 {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: u32 = if UInt32ConditionalSelectGen::<u32>::turboshaft_select_combine_unittest_Is32_const_22130(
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

impl ConditionalSelectGen<u32, usize> {
    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_usize_ref_Gra_4ff01(
        m: *mut BufferedRawMachineAssemblerTester<usize>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_usize_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<u32>::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_b3abf(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_6051e(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<usize>::turboshaft_Return_OpIndex_37aef(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<usize>::turboshaft_Return_OpIndex_37aef(
                    Self::m(this),
                    UInt32ConditionalSelectGen::<usize>::turboshaft_select_combine_unittest_AddBinopUse_71901(
                        this as *mut UInt32ConditionalSelectGen<usize>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<usize>::turboshaft_Return_OpIndex_37aef(
                    Self::m(this),
                    Self::turboshaft_select_combine_unittest_AddBranchAndUse_91850(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_6051e(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt32ConditionalSelectGen::<usize>::turboshaft_select_combine_unittest_Is32_const_a53dc(
            this as *const UInt32ConditionalSelectGen<usize>,
        ) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        };
        (*this).bin_node_ = (*Self::binw(this)).MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            lhs,
            rhs,
        );
        let cond = (*Self::cmpw(this))
            .MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
                &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::bin_node(this),
                zero,
            )
            .base;
        (*this).select_ = Self::MakeSelect(this, selectop, cond, tval, fval);
        (*this).select_op_ = selectop;
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBranchAndUse_91850(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_const::<SelectOp>(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V::<WordWithBits<32>>::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_3c990(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::select(this)), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(cond_second_input));
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_57cc7(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::select(this)), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(cond_second_input));
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::select(this)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond_second_input));
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_693a8(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::select(this)), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(cond_second_input));
            }
            _ => {}
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, cond, Self::blocka(this), Self::blockb(this), branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt32ConditionalSelectGen::<usize>::turboshaft_select_combine_unittest_AddBinopUse_71901(
            this as *mut UInt32ConditionalSelectGen<usize>,
        );
        BufferedRawMachineAssemblerTester::<usize>::turboshaft_Return_OpIndex_37aef(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_u32_u32_usize_usize(this: *mut Self, lhs: u32, rhs: u32, tval: usize, fval: usize) -> usize {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: usize = if UInt32ConditionalSelectGen::<usize>::turboshaft_select_combine_unittest_Is32_const_a53dc(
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

impl ConditionalSelectGen<usize, f64> {
    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_f64_ref_Graph_13afc(
        m: *mut BufferedRawMachineAssemblerTester<f64>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_f64_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<usize>::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_59ded(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_7e4cd(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<f64>::turboshaft_Return_OpIndex_18d41(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<f64>::turboshaft_Return_OpIndex_18d41(
                    Self::m(this),
                    UInt64ConditionalSelectGen::<f64>::turboshaft_select_combine_unittest_AddBinopUse_46a98(
                        this as *mut UInt64ConditionalSelectGen<f64>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<f64>::turboshaft_Return_OpIndex_18d41(
                    Self::m(this),
                    Self::turboshaft_select_combine_unittest_AddBranchAndUse_b4557(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_7e4cd(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt64ConditionalSelectGen::<f64>::turboshaft_select_combine_unittest_Is32_const_474b8(
            this as *const UInt64ConditionalSelectGen<f64>,
        ) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        };
        (*this).bin_node_ = (*Self::binw(this)).MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            lhs,
            rhs,
        );
        let cond = (*Self::cmpw(this))
            .MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
                &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::bin_node(this),
                zero,
            )
            .base;
        (*this).select_ = Self::MakeSelect(this, selectop, cond, tval, fval);
        (*this).select_op_ = selectop;
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBranchAndUse_b4557(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_const::<SelectOp>(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V::<WordWithBits<32>>::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_3c990(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::select(this)), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(cond_second_input));
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_57cc7(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::select(this)), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(cond_second_input));
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::select(this)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond_second_input));
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_693a8(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::select(this)), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(cond_second_input));
            }
            _ => {}
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, cond, Self::blocka(this), Self::blockb(this), branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt64ConditionalSelectGen::<f64>::turboshaft_select_combine_unittest_AddBinopUse_46a98(
            this as *mut UInt64ConditionalSelectGen<f64>,
        );
        BufferedRawMachineAssemblerTester::<f64>::turboshaft_Return_OpIndex_18d41(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_usize_usize_f64_f64(this: *mut Self, lhs: usize, rhs: usize, tval: f64, fval: f64) -> f64 {
        let bin_node_res = (*Self::binw(this)).eval_usize(lhs, rhs);
        let mut res: f64 = if UInt64ConditionalSelectGen::<f64>::turboshaft_select_combine_unittest_Is32_const_474b8(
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

impl ConditionalSelectGen<usize, f32> {
    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_f32_ref_Graph_47164(
        m: *mut BufferedRawMachineAssemblerTester<f32>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_f32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<usize>::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_6764a(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_f391c(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<f32>::turboshaft_Return_OpIndex_cb654(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<f32>::turboshaft_Return_OpIndex_cb654(
                    Self::m(this),
                    UInt64ConditionalSelectGen::<f32>::turboshaft_select_combine_unittest_AddBinopUse_94ba7(
                        this as *mut UInt64ConditionalSelectGen<f32>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<f32>::turboshaft_Return_OpIndex_cb654(
                    Self::m(this),
                    Self::turboshaft_select_combine_unittest_AddBranchAndUse_5a923(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_f391c(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt64ConditionalSelectGen::<f32>::turboshaft_select_combine_unittest_Is32_const_f9943(
            this as *const UInt64ConditionalSelectGen<f32>,
        ) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        };
        (*this).bin_node_ = (*Self::binw(this)).MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            lhs,
            rhs,
        );
        let cond = (*Self::cmpw(this))
            .MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
                &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::bin_node(this),
                zero,
            )
            .base;
        (*this).select_ = Self::MakeSelect(this, selectop, cond, tval, fval);
        (*this).select_op_ = selectop;
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBranchAndUse_5a923(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_const::<SelectOp>(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V::<WordWithBits<32>>::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_3c990(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::select(this)), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(cond_second_input));
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_57cc7(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::select(this)), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(cond_second_input));
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::select(this)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond_second_input));
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_693a8(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::select(this)), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(cond_second_input));
            }
            _ => {}
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, cond, Self::blocka(this), Self::blockb(this), branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt64ConditionalSelectGen::<f32>::turboshaft_select_combine_unittest_AddBinopUse_94ba7(
            this as *mut UInt64ConditionalSelectGen<f32>,
        );
        BufferedRawMachineAssemblerTester::<f32>::turboshaft_Return_OpIndex_cb654(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_usize_usize_f32_f32(this: *mut Self, lhs: usize, rhs: usize, tval: f32, fval: f32) -> f32 {
        let bin_node_res = (*Self::binw(this)).eval_usize(lhs, rhs);
        let mut res: f32 = if UInt64ConditionalSelectGen::<f32>::turboshaft_select_combine_unittest_Is32_const_f9943(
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

impl ConditionalSelectGen<usize, u32> {
    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_u32_ref_Graph_2d021(
        m: *mut BufferedRawMachineAssemblerTester<u32>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<usize>::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_f6035(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_d3f2a(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<u32>::turboshaft_Return_OpIndex_41345(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<u32>::turboshaft_Return_OpIndex_41345(
                    Self::m(this),
                    UInt64ConditionalSelectGen::<u32>::turboshaft_select_combine_unittest_AddBinopUse_f016f(
                        this as *mut UInt64ConditionalSelectGen<u32>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<u32>::turboshaft_Return_OpIndex_41345(
                    Self::m(this),
                    Self::turboshaft_select_combine_unittest_AddBranchAndUse_4149e(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_d3f2a(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt64ConditionalSelectGen::<u32>::turboshaft_select_combine_unittest_Is32_const_2df7e(
            this as *const UInt64ConditionalSelectGen<u32>,
        ) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        };
        (*this).bin_node_ = (*Self::binw(this)).MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            lhs,
            rhs,
        );
        let cond = (*Self::cmpw(this))
            .MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
                &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::bin_node(this),
                zero,
            )
            .base;
        (*this).select_ = Self::MakeSelect(this, selectop, cond, tval, fval);
        (*this).select_op_ = selectop;
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBranchAndUse_4149e(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_const::<SelectOp>(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V::<WordWithBits<32>>::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_3c990(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::select(this)), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(cond_second_input));
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_57cc7(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::select(this)), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(cond_second_input));
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::select(this)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond_second_input));
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_693a8(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::select(this)), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(cond_second_input));
            }
            _ => {}
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, cond, Self::blocka(this), Self::blockb(this), branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt64ConditionalSelectGen::<u32>::turboshaft_select_combine_unittest_AddBinopUse_f016f(
            this as *mut UInt64ConditionalSelectGen<u32>,
        );
        BufferedRawMachineAssemblerTester::<u32>::turboshaft_Return_OpIndex_41345(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }

    #[inline]
    pub unsafe fn expected_usize_usize_u32_u32(this: *mut Self, lhs: usize, rhs: usize, tval: u32, fval: u32) -> u32 {
        let bin_node_res = (*Self::binw(this)).eval_usize(lhs, rhs);
        let mut res: u32 = if UInt64ConditionalSelectGen::<u32>::turboshaft_select_combine_unittest_Is32_const_2df7e(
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

impl ConditionalSelectGen<usize, usize> {
    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_usize_ref_Gra_8f3a2(
        m: *mut BufferedRawMachineAssemblerTester<usize>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_usize_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper::<usize>::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_68730(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_70095(
            this, select_op, lhs, rhs, tval, fval,
        );
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester::<usize>::turboshaft_Return_OpIndex_37aef(
                    Self::m(this),
                    Self::select(this),
                );
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester::<usize>::turboshaft_Return_OpIndex_37aef(
                    Self::m(this),
                    UInt64ConditionalSelectGen::<usize>::turboshaft_select_combine_unittest_AddBinopUse_2803e(
                        this as *mut UInt64ConditionalSelectGen<usize>,
                    ),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester::<usize>::turboshaft_Return_OpIndex_37aef(
                    Self::m(this),
                    Self::turboshaft_select_combine_unittest_AddBranchAndUse_447f8(this),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_CompareAndSelect_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_70095(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt64ConditionalSelectGen::<usize>::turboshaft_select_combine_unittest_Is32_const_3dc88(
            this as *const UInt64ConditionalSelectGen<usize>,
        ) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Constant_usize_5ae04(
                &raw mut (*Self::m(this))
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                0,
            )
            .base
        };
        (*this).bin_node_ = (*Self::binw(this)).MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            lhs,
            rhs,
        );
        let cond = (*Self::cmpw(this))
            .MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
                &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::bin_node(this),
                zero,
            )
            .base;
        (*this).select_ = Self::MakeSelect(this, selectop, cond, tval, fval);
        (*this).select_op_ = selectop;
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBranchAndUse_447f8(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_const::<SelectOp>(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V::<WordWithBits<32>>::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_3c990(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::select(this)), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(cond_second_input));
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_57cc7(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::select(this)), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(cond_second_input));
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::select(this)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond_second_input));
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_693a8(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::select(this)), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(cond_second_input));
            }
            _ => {}
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f4604(&raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, cond, Self::blocka(this), Self::blockb(this), branch_hint::kNone);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt64ConditionalSelectGen::<usize>::turboshaft_select_combine_unittest_AddBinopUse_2803e(
            this as *mut UInt64ConditionalSelectGen<usize>,
        );
        BufferedRawMachineAssemblerTester::<usize>::turboshaft_Return_OpIndex_37aef(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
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
        let mut res: usize = if UInt64ConditionalSelectGen::<usize>::turboshaft_select_combine_unittest_Is32_const_3dc88(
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
    pub unsafe fn binw(this: *mut Self) -> *mut IntBinopWrapper<CondType> { &raw mut (*this).binw_ }

    #[inline]
    pub unsafe fn cmpw(this: *mut Self) -> *mut CompareWrapper { &raw mut (*this).cmpw_ }

    #[inline]
    pub unsafe fn select(this: *const Self) -> OpIndex { (*this).select_ }

    #[inline]
    pub unsafe fn select_op(this: *const Self) -> SelectOperator { (*this).select_op_ }

    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> OpIndex { (*this).bin_node_ }

    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }

    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }

    #[inline]
    pub unsafe fn MakeSelect(
        this: *mut Self,
        op: SelectOperator,
        cond: OpIndex,
        vtrue: OpIndex,
        vfalse: OpIndex,
    ) -> OpIndex {
        match op {
            select_operator::kWord32 => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word64(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat32 => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Float32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Float64(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_vtable<ResultType> {
    pub AddBinopUse: unsafe fn(*mut UInt32ConditionalSelectGen<ResultType>) -> OpIndex,
    pub Is32: unsafe fn(*const UInt32ConditionalSelectGen<ResultType>) -> bool,
    pub _of: std::marker::PhantomData<ResultType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen<ResultType> {
    pub base: ConditionalSelectGen<u32, ResultType>,
    pub _of: std::marker::PhantomData<ResultType>,
}

pub static UInt32ConditionalSelectGen_f64_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_vtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_vtable::<f64> {
            AddBinopUse: UInt32ConditionalSelectGen::<f64>::turboshaft_select_combine_unittest_AddBinopUse_0e02d,
            Is32: UInt32ConditionalSelectGen::<f64>::turboshaft_select_combine_unittest_Is32_const_504a2,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt32ConditionalSelectGen<f64> {
    #[inline]
    pub unsafe fn new_BufferedRawMachineAssemblerTester_f64_ref(
        p1: *mut BufferedRawMachineAssemblerTester<f64>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, f64>::turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_f64_ref_Graph_a987f(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBinopUse_0e02d(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGen::<u32, f64>::m(this as *mut ConditionalSelectGen<u32, f64>);
        match ConditionalSelectGen::<u32, f64>::select_op(this as *const ConditionalSelectGen<u32, f64>) {
            select_operator::kFloat32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Add_ConstOrV_Float32_f32_ConstOrV_Float32_f32_c9aa1(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(ConditionalSelectGen::<u32, f64>::select(this as *const ConditionalSelectGen<u32, f64>)), ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint32ToFloat32_ConstOrV_Word32_u32_39154(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, f64>::bin_node(this as *const ConditionalSelectGen<u32, f64>))))).base,
            select_operator::kFloat64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_70e1d(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(ConditionalSelectGen::<u32, f64>::select(this as *const ConditionalSelectGen<u32, f64>)), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint32ToFloat64_ConstOrV_Word32_u32_cf8ae(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, f64>::bin_node(this as *const ConditionalSelectGen<u32, f64>))))).base,
            select_operator::kWord32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, f64>::select(this as *const ConditionalSelectGen<u32, f64>)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, f64>::bin_node(this as *const ConditionalSelectGen<u32, f64>))).base,
            select_operator::kWord64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Add_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a4498(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<u32, f64>::select(this as *const ConditionalSelectGen<u32, f64>)), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_365c5(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, f64>::bin_node(this as *const ConditionalSelectGen<u32, f64>))))).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_Is32_const_504a2(this: *const Self) -> bool { true }
}

pub static UInt32ConditionalSelectGen_f32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_vtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_vtable::<f32> {
            AddBinopUse: UInt32ConditionalSelectGen::<f32>::turboshaft_select_combine_unittest_AddBinopUse_f1a74,
            Is32: UInt32ConditionalSelectGen::<f32>::turboshaft_select_combine_unittest_Is32_const_df847,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt32ConditionalSelectGen<f32> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<f32>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, f32>::turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_f32_ref_Graph_f8c03(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBinopUse_f1a74(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGen::<u32, f32>::m(this as *mut ConditionalSelectGen<u32, f32>);
        match ConditionalSelectGen::<u32, f32>::select_op(this as *const ConditionalSelectGen<u32, f32>) {
            select_operator::kFloat32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Add_ConstOrV_Float32_f32_ConstOrV_Float32_f32_c9aa1(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(ConditionalSelectGen::<u32, f32>::select(this as *const ConditionalSelectGen<u32, f32>)), ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint32ToFloat32_ConstOrV_Word32_u32_39154(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, f32>::bin_node(this as *const ConditionalSelectGen<u32, f32>))))).base,
            select_operator::kFloat64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_70e1d(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(ConditionalSelectGen::<u32, f32>::select(this as *const ConditionalSelectGen<u32, f32>)), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint32ToFloat64_ConstOrV_Word32_u32_cf8ae(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, f32>::bin_node(this as *const ConditionalSelectGen<u32, f32>))))).base,
            select_operator::kWord32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, f32>::select(this as *const ConditionalSelectGen<u32, f32>)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, f32>::bin_node(this as *const ConditionalSelectGen<u32, f32>))).base,
            select_operator::kWord64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Add_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a4498(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<u32, f32>::select(this as *const ConditionalSelectGen<u32, f32>)), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_365c5(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, f32>::bin_node(this as *const ConditionalSelectGen<u32, f32>))))).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_Is32_const_df847(this: *const Self) -> bool { true }
}

pub static UInt32ConditionalSelectGen_u32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_vtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_vtable::<u32> {
            AddBinopUse: UInt32ConditionalSelectGen::<u32>::turboshaft_select_combine_unittest_AddBinopUse_17510,
            Is32: UInt32ConditionalSelectGen::<u32>::turboshaft_select_combine_unittest_Is32_const_22130,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt32ConditionalSelectGen<u32> {
    #[inline]
    pub unsafe fn new_BufferedRawMachineAssemblerTester_u32_ref(
        p1: *mut BufferedRawMachineAssemblerTester<u32>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, u32>::turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_u32_ref_Graph_987c9(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_u32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBinopUse_17510(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGen::<u32, u32>::m(this as *mut ConditionalSelectGen<u32, u32>);
        match ConditionalSelectGen::<u32, u32>::select_op(this as *const ConditionalSelectGen<u32, u32>) {
            select_operator::kFloat32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Add_ConstOrV_Float32_f32_ConstOrV_Float32_f32_c9aa1(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(ConditionalSelectGen::<u32, u32>::select(this as *const ConditionalSelectGen<u32, u32>)), ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint32ToFloat32_ConstOrV_Word32_u32_39154(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, u32>::bin_node(this as *const ConditionalSelectGen<u32, u32>))))).base,
            select_operator::kFloat64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_70e1d(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(ConditionalSelectGen::<u32, u32>::select(this as *const ConditionalSelectGen<u32, u32>)), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint32ToFloat64_ConstOrV_Word32_u32_cf8ae(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, u32>::bin_node(this as *const ConditionalSelectGen<u32, u32>))))).base,
            select_operator::kWord32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, u32>::select(this as *const ConditionalSelectGen<u32, u32>)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, u32>::bin_node(this as *const ConditionalSelectGen<u32, u32>))).base,
            select_operator::kWord64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Add_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a4498(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<u32, u32>::select(this as *const ConditionalSelectGen<u32, u32>)), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_365c5(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, u32>::bin_node(this as *const ConditionalSelectGen<u32, u32>))))).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_Is32_const_22130(this: *const Self) -> bool { true }
}

pub static UInt32ConditionalSelectGen_usize_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_vtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_vtable::<usize> {
            AddBinopUse: UInt32ConditionalSelectGen::<usize>::turboshaft_select_combine_unittest_AddBinopUse_71901,
            Is32: UInt32ConditionalSelectGen::<usize>::turboshaft_select_combine_unittest_Is32_const_a53dc,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt32ConditionalSelectGen<usize> {
    #[inline]
    pub unsafe fn new_BufferedRawMachineAssemblerTester_usize_ref(
        p1: *mut BufferedRawMachineAssemblerTester<usize>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, usize>::turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_usize_ref_Gra_4ff01(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_usize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBinopUse_71901(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGen::<u32, usize>::m(this as *mut ConditionalSelectGen<u32, usize>);
        match ConditionalSelectGen::<u32, usize>::select_op(this as *const ConditionalSelectGen<u32, usize>) {
            select_operator::kFloat32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Add_ConstOrV_Float32_f32_ConstOrV_Float32_f32_c9aa1(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(ConditionalSelectGen::<u32, usize>::select(this as *const ConditionalSelectGen<u32, usize>)), ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint32ToFloat32_ConstOrV_Word32_u32_39154(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, usize>::bin_node(this as *const ConditionalSelectGen<u32, usize>))))).base,
            select_operator::kFloat64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_70e1d(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(ConditionalSelectGen::<u32, usize>::select(this as *const ConditionalSelectGen<u32, usize>)), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint32ToFloat64_ConstOrV_Word32_u32_cf8ae(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, usize>::bin_node(this as *const ConditionalSelectGen<u32, usize>))))).base,
            select_operator::kWord32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, usize>::select(this as *const ConditionalSelectGen<u32, usize>)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, usize>::bin_node(this as *const ConditionalSelectGen<u32, usize>))).base,
            select_operator::kWord64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Add_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a4498(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<u32, usize>::select(this as *const ConditionalSelectGen<u32, usize>)), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_365c5(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<u32, usize>::bin_node(this as *const ConditionalSelectGen<u32, usize>))))).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_Is32_const_a53dc(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_vtable<ResultType> {
    pub AddBinopUse: unsafe fn(*mut UInt64ConditionalSelectGen<ResultType>) -> OpIndex,
    pub Is32: unsafe fn(*const UInt64ConditionalSelectGen<ResultType>) -> bool,
    pub _of: std::marker::PhantomData<ResultType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen<ResultType> {
    pub base: ConditionalSelectGen<usize, ResultType>,
    pub _of: std::marker::PhantomData<ResultType>,
}

pub static UInt64ConditionalSelectGen_f64_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_vtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_vtable::<f64> {
            AddBinopUse: UInt64ConditionalSelectGen::<f64>::turboshaft_select_combine_unittest_AddBinopUse_46a98,
            Is32: UInt64ConditionalSelectGen::<f64>::turboshaft_select_combine_unittest_Is32_const_474b8,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt64ConditionalSelectGen<f64> {
    #[inline]
    pub unsafe fn new_BufferedRawMachineAssemblerTester_f64_ref(
        p1: *mut BufferedRawMachineAssemblerTester<f64>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, f64>::turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_f64_ref_Graph_13afc(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBinopUse_46a98(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGen::<usize, f64>::m(this as *mut ConditionalSelectGen<usize, f64>);
        match ConditionalSelectGen::<usize, f64>::select_op(this as *const ConditionalSelectGen<usize, f64>) {
            select_operator::kFloat32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Add_ConstOrV_Float32_f32_ConstOrV_Float32_f32_c9aa1(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(ConditionalSelectGen::<usize, f64>::select(this as *const ConditionalSelectGen<usize, f64>)), ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint64ToFloat32_ConstOrV_Word64_usize_a311d(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, f64>::bin_node(this as *const ConditionalSelectGen<usize, f64>))))).base,
            select_operator::kFloat64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_70e1d(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(ConditionalSelectGen::<usize, f64>::select(this as *const ConditionalSelectGen<usize, f64>)), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint64ToFloat64_ConstOrV_Word64_usize_9f7dd(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, f64>::bin_node(this as *const ConditionalSelectGen<usize, f64>))))).base,
            select_operator::kWord32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<usize, f64>::select(this as *const ConditionalSelectGen<usize, f64>)), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_6e747(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, f64>::bin_node(this as *const ConditionalSelectGen<usize, f64>))))).base,
            select_operator::kWord64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Add_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a4498(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, f64>::select(this as *const ConditionalSelectGen<usize, f64>)), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, f64>::bin_node(this as *const ConditionalSelectGen<usize, f64>))).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_Is32_const_474b8(this: *const Self) -> bool { false }
}

pub static UInt64ConditionalSelectGen_f32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_vtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_vtable::<f32> {
            AddBinopUse: UInt64ConditionalSelectGen::<f32>::turboshaft_select_combine_unittest_AddBinopUse_94ba7,
            Is32: UInt64ConditionalSelectGen::<f32>::turboshaft_select_combine_unittest_Is32_const_f9943,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt64ConditionalSelectGen<f32> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<f32>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, f32>::turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_f32_ref_Graph_47164(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBinopUse_94ba7(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGen::<usize, f32>::m(this as *mut ConditionalSelectGen<usize, f32>);
        match ConditionalSelectGen::<usize, f32>::select_op(this as *const ConditionalSelectGen<usize, f32>) {
            select_operator::kFloat32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Add_ConstOrV_Float32_f32_ConstOrV_Float32_f32_c9aa1(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(ConditionalSelectGen::<usize, f32>::select(this as *const ConditionalSelectGen<usize, f32>)), ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint64ToFloat32_ConstOrV_Word64_usize_a311d(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, f32>::bin_node(this as *const ConditionalSelectGen<usize, f32>))))).base,
            select_operator::kFloat64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_70e1d(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(ConditionalSelectGen::<usize, f32>::select(this as *const ConditionalSelectGen<usize, f32>)), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint64ToFloat64_ConstOrV_Word64_usize_9f7dd(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, f32>::bin_node(this as *const ConditionalSelectGen<usize, f32>))))).base,
            select_operator::kWord32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<usize, f32>::select(this as *const ConditionalSelectGen<usize, f32>)), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_6e747(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, f32>::bin_node(this as *const ConditionalSelectGen<usize, f32>))))).base,
            select_operator::kWord64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Add_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a4498(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, f32>::select(this as *const ConditionalSelectGen<usize, f32>)), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, f32>::bin_node(this as *const ConditionalSelectGen<usize, f32>))).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_Is32_const_f9943(this: *const Self) -> bool { false }
}

pub static UInt64ConditionalSelectGen_u32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_vtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_vtable::<u32> {
            AddBinopUse: UInt64ConditionalSelectGen::<u32>::turboshaft_select_combine_unittest_AddBinopUse_f016f,
            Is32: UInt64ConditionalSelectGen::<u32>::turboshaft_select_combine_unittest_Is32_const_2df7e,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt64ConditionalSelectGen<u32> {
    #[inline]
    pub unsafe fn new_BufferedRawMachineAssemblerTester_u32_ref(
        p1: *mut BufferedRawMachineAssemblerTester<u32>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, u32>::turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_u32_ref_Graph_2d021(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_u32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBinopUse_f016f(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGen::<usize, u32>::m(this as *mut ConditionalSelectGen<usize, u32>);
        match ConditionalSelectGen::<usize, u32>::select_op(this as *const ConditionalSelectGen<usize, u32>) {
            select_operator::kFloat32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Add_ConstOrV_Float32_f32_ConstOrV_Float32_f32_c9aa1(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(ConditionalSelectGen::<usize, u32>::select(this as *const ConditionalSelectGen<usize, u32>)), ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint64ToFloat32_ConstOrV_Word64_usize_a311d(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, u32>::bin_node(this as *const ConditionalSelectGen<usize, u32>))))).base,
            select_operator::kFloat64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_70e1d(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(ConditionalSelectGen::<usize, u32>::select(this as *const ConditionalSelectGen<usize, u32>)), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint64ToFloat64_ConstOrV_Word64_usize_9f7dd(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, u32>::bin_node(this as *const ConditionalSelectGen<usize, u32>))))).base,
            select_operator::kWord32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<usize, u32>::select(this as *const ConditionalSelectGen<usize, u32>)), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_6e747(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, u32>::bin_node(this as *const ConditionalSelectGen<usize, u32>))))).base,
            select_operator::kWord64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Add_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a4498(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, u32>::select(this as *const ConditionalSelectGen<usize, u32>)), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, u32>::bin_node(this as *const ConditionalSelectGen<usize, u32>))).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_Is32_const_2df7e(this: *const Self) -> bool { false }
}

pub static UInt64ConditionalSelectGen_usize_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_vtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_vtable::<usize> {
            AddBinopUse: UInt64ConditionalSelectGen::<usize>::turboshaft_select_combine_unittest_AddBinopUse_2803e,
            Is32: UInt64ConditionalSelectGen::<usize>::turboshaft_select_combine_unittest_Is32_const_3dc88,
            _of: std::marker::PhantomData,
        },
    },));

impl UInt64ConditionalSelectGen<usize> {
    #[inline]
    pub unsafe fn new_BufferedRawMachineAssemblerTester_usize_ref(
        p1: *mut BufferedRawMachineAssemblerTester<usize>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, usize>::turboshaft_select_combine_unittest_new_BufferedRawMachineAssemblerTester_usize_ref_Gra_8f3a2(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_usize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_AddBinopUse_2803e(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGen::<usize, usize>::m(this as *mut ConditionalSelectGen<usize, usize>);
        match ConditionalSelectGen::<usize, usize>::select_op(this as *const ConditionalSelectGen<usize, usize>) {
            select_operator::kFloat32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Add_ConstOrV_Float32_f32_ConstOrV_Float32_f32_c9aa1(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(ConditionalSelectGen::<usize, usize>::select(this as *const ConditionalSelectGen<usize, usize>)), ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint64ToFloat32_ConstOrV_Word64_usize_a311d(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, usize>::bin_node(this as *const ConditionalSelectGen<usize, usize>))))).base,
            select_operator::kFloat64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_70e1d(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(ConditionalSelectGen::<usize, usize>::select(this as *const ConditionalSelectGen<usize, usize>)), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_ChangeUint64ToFloat64_ConstOrV_Word64_usize_9f7dd(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, usize>::bin_node(this as *const ConditionalSelectGen<usize, usize>))))).base,
            select_operator::kWord32 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(ConditionalSelectGen::<usize, usize>::select(this as *const ConditionalSelectGen<usize, usize>)), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_6e747(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, usize>::bin_node(this as *const ConditionalSelectGen<usize, usize>))))).base,
            select_operator::kWord64 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Add_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a4498(&raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, usize>::select(this as *const ConditionalSelectGen<usize, usize>)), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(ConditionalSelectGen::<usize, usize>::bin_node(this as *const ConditionalSelectGen<usize, usize>))).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_select_combine_unittest_Is32_const_3dc88(this: *const Self) -> bool { false }
}

pub static int32_cmp_opcodes: rt::Const<[TurboshaftComparison; 5]> = rt::Const::new([
    turboshaft_comparison::kWord32Equal,
    turboshaft_comparison::kInt32LessThan,
    turboshaft_comparison::kInt32LessThanOrEqual,
    turboshaft_comparison::kUint32LessThan,
    turboshaft_comparison::kUint32LessThanOrEqual,
]);

pub static int32_bin_opcodes: rt::Const<[TurboshaftBinop; 6]> = rt::Const::new([
    turboshaft_binop::kWord32Add,
    turboshaft_binop::kWord32Sub,
    turboshaft_binop::kWord32Mul,
    turboshaft_binop::kWord32BitwiseAnd,
    turboshaft_binop::kWord32BitwiseOr,
    turboshaft_binop::kWord32BitwiseXor,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test_vtable {
        destroy: TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SelectIsSupported(select_operator::kWord32) {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int32_cmp_opcodes.p()) {
                for bin in rt::values_in(int32_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<u32>);
                    BufferedRawMachineAssemblerTester::<u32>::ctor_MachineType_e398(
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
                    let lhs = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 3);
                    ConditionalSelectGen::<u32, u32>::turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_a1c8d(&raw mut gen_.base, select_operator::kWord32, lhs, rhs, tval, fval);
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c9de);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    270,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                270,
            ),
            unique_ptr_c9de::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test,
                >::internal_new_e1291());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test_vtable {
        destroy: TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SelectIsSupported(select_operator::kWord64) {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int32_cmp_opcodes.p()) {
                for bin in rt::values_in(int32_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<usize>);
                    BufferedRawMachineAssemblerTester::<usize>::ctor_MachineType_0efe(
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
                    let lhs = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 3);
                    ConditionalSelectGen::<u32, usize>::turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_b3abf(&raw mut gen_.base, select_operator::kWord64, lhs, rhs, tval, fval);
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_426f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    300,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                300,
            ),
            unique_ptr_426f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test,
                >::internal_new_e429d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test_vtable {
        destroy: TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SelectIsSupported(select_operator::kFloat32) {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int32_cmp_opcodes.p()) {
                for bin in rt::values_in(int32_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<f32>);
                    BufferedRawMachineAssemblerTester::<f32>::ctor_MachineType_5998(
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
                    let lhs = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 3);
                    ConditionalSelectGen::<u32, f32>::turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_49f44(&raw mut gen_.base, select_operator::kFloat32, lhs, rhs, tval, fval);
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ef2d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    332,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                332,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                332,
            ),
            unique_ptr_ef2d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test,
                >::internal_new_1efe3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test_vtable {
        destroy: TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SelectIsSupported(select_operator::kFloat64) {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int32_cmp_opcodes.p()) {
                for bin in rt::values_in(int32_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<f64>);
                    BufferedRawMachineAssemblerTester::<f64>::ctor_MachineType_424d(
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
                    let lhs = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 3);
                    ConditionalSelectGen::<u32, f64>::turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_e4637(&raw mut gen_.base, select_operator::kFloat64, lhs, rhs, tval, fval);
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_18f0_218f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    362,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                362,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                362,
            ),
            __Cr_unique_ptr_18f0_218f0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test,
                >::internal_new_b90cc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static int64_bin_opcodes: rt::Const<[TurboshaftBinop; 6]> = rt::Const::new([
    turboshaft_binop::kWord64Add,
    turboshaft_binop::kWord64Sub,
    turboshaft_binop::kWord64Mul,
    turboshaft_binop::kWord64BitwiseAnd,
    turboshaft_binop::kWord64BitwiseOr,
    turboshaft_binop::kWord64BitwiseXor,
]);

pub static int64_cmp_opcodes: rt::Const<[TurboshaftComparison; 5]> = rt::Const::new([
    turboshaft_comparison::kWord64Equal,
    turboshaft_comparison::kInt64LessThan,
    turboshaft_comparison::kInt64LessThanOrEqual,
    turboshaft_comparison::kUint64LessThan,
    turboshaft_comparison::kUint64LessThanOrEqual,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test_vtable {
        destroy: TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SelectIsSupported(select_operator::kWord32) {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int64_cmp_opcodes.p()) {
                for bin in rt::values_in(int64_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<u32>);
                    BufferedRawMachineAssemblerTester::<u32>::ctor_MachineType_e398(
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
                    let lhs = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 3);
                    ConditionalSelectGen::<usize, u32>::turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_f6035(&raw mut gen_.base, select_operator::kWord32, lhs, rhs, tval, fval);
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3d16);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    403,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                403,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                403,
            ),
            unique_ptr_3d16::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test,
                >::internal_new_72e58());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test_vtable {
        destroy: TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SelectIsSupported(select_operator::kWord64) {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int64_cmp_opcodes.p()) {
                for bin in rt::values_in(int64_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<usize>);
                    BufferedRawMachineAssemblerTester::<usize>::ctor_MachineType_0efe(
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
                    let lhs = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<usize>::Parameter(m, 3);
                    ConditionalSelectGen::<usize, usize>::turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_68730(&raw mut gen_.base, select_operator::kWord64, lhs, rhs, tval, fval);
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3fa8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    433,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                433,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                433,
            ),
            unique_ptr_3fa8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test,
                >::internal_new_6053d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test_vtable {
        destroy: TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SelectIsSupported(select_operator::kFloat32) {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int64_cmp_opcodes.p()) {
                for bin in rt::values_in(int64_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<f32>);
                    BufferedRawMachineAssemblerTester::<f32>::ctor_MachineType_5998(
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
                    let lhs = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f32>::Parameter(m, 3);
                    ConditionalSelectGen::<usize, f32>::turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_6764a(&raw mut gen_.base, select_operator::kFloat32, lhs, rhs, tval, fval);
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b7fd_8b7fd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                465,
            ),
            __Cr_unique_ptr_b7fd_8b7fd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test,
                >::internal_new_17271());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test_vtable {
        destroy: TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !SelectIsSupported(select_operator::kFloat64) {
            return;
        }
        for config in rt::values_in(graph_configs.p()) {
            for cmp in rt::values_in(int64_cmp_opcodes.p()) {
                for bin in rt::values_in(int64_bin_opcodes.p()) {
                    rt::local!(m, BufferedRawMachineAssemblerTester<f64>);
                    BufferedRawMachineAssemblerTester::<f64>::ctor_MachineType_424d(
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
                    let lhs = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 3);
                    ConditionalSelectGen::<usize, f64>::turboshaft_select_combine_unittest_BuildGraph_SelectOperator_OpIndex_OpIndex_OpIndex_OpIndex_59ded(&raw mut gen_.base, select_operator::kFloat64, lhs, rhs, tval, fval);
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_940a_d940a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    495,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                495,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                495,
            ),
            __Cr_unique_ptr_940a_d940a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test>,
                >(TestFactoryImpl::<
                    TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test,
                >::internal_new_b7a09());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}
