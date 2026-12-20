// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-select-combine-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, V_Word32,
};
use crate::src::compiler::turboshaft::operations::{Operation, SelectOp, SupportedOperations, select_op_implementation};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::copies::base::logging::CmpEQImpl_u32_u32;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{
    BufferedRawMachineAssemblerTester_f32, BufferedRawMachineAssemblerTester_f64,
    BufferedRawMachineAssemblerTester_u32, BufferedRawMachineAssemblerTester_usize, CompareWrapper,
    IntBinopWrapper_u32, IntBinopWrapper_usize, TurboshaftBinop, TurboshaftComparison, turboshaft_binop,
    turboshaft_comparison,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_6445_712_e6445, __Cr_make_unique_a288_712_6a288, __Cr_unique_ptr_18f0_218f0,
    __Cr_unique_ptr_940a_d940a, __Cr_unique_ptr_b7fd_8b7fd, make_unique_3ac9, make_unique_3f10, make_unique_4c67,
    make_unique_63eb, make_unique_d974, make_unique_f17d, unique_ptr_3d16, unique_ptr_3fa8, unique_ptr_426f,
    unique_ptr_c9de, unique_ptr_ef2d,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_90ae, CmpEQImpl_e87b};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_2b4a, Assembler_LoadStoreSimplificationReducer,
};
use crate::test_::unittests::copies::test_::common::value_helper::{FloatCompareWrapper_f32, FloatCompareWrapper_f64};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithIsolateAndZone, SuiteApiResolver_TestWithIsolateAndZone,
};
use crate::test_::unittests::test_utils::{TestWithIsolateAndZone, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_u32_f64_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_u32_f64) -> OpIndex,
    pub Is32: unsafe fn(*const ConditionalSelectGen_u32_f64) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_u32_f64 {
    pub vptr: *const rt::Table,
    pub m_: *mut BufferedRawMachineAssemblerTester_f64,
    pub config_: GraphConfig,
    pub cmpw_: CompareWrapper,
    pub binw_: IntBinopWrapper_u32,
    pub bin_node_: OpIndex,
    pub select_: OpIndex,
    pub select_op_: SelectOperator,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
}

pub static ConditionalSelectGen_u32_f64_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_u32_f64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_u32_f64_vtable {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_u32_f32_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_u32_f32) -> OpIndex,
    pub Is32: unsafe fn(*const ConditionalSelectGen_u32_f32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_u32_f32 {
    pub vptr: *const rt::Table,
    pub m_: *mut BufferedRawMachineAssemblerTester_f32,
    pub config_: GraphConfig,
    pub cmpw_: CompareWrapper,
    pub binw_: IntBinopWrapper_u32,
    pub bin_node_: OpIndex,
    pub select_: OpIndex,
    pub select_op_: SelectOperator,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
}

pub static ConditionalSelectGen_u32_f32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_u32_f32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_u32_f32_vtable {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_u32_u32_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_u32_u32) -> OpIndex,
    pub Is32: unsafe fn(*const ConditionalSelectGen_u32_u32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_u32_u32 {
    pub vptr: *const rt::Table,
    pub m_: *mut BufferedRawMachineAssemblerTester_u32,
    pub config_: GraphConfig,
    pub cmpw_: CompareWrapper,
    pub binw_: IntBinopWrapper_u32,
    pub bin_node_: OpIndex,
    pub select_: OpIndex,
    pub select_op_: SelectOperator,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
}

pub static ConditionalSelectGen_u32_u32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_u32_u32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_u32_u32_vtable {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_u32_usize_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_u32_usize) -> OpIndex,
    pub Is32: unsafe fn(*const ConditionalSelectGen_u32_usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_u32_usize {
    pub vptr: *const rt::Table,
    pub m_: *mut BufferedRawMachineAssemblerTester_usize,
    pub config_: GraphConfig,
    pub cmpw_: CompareWrapper,
    pub binw_: IntBinopWrapper_u32,
    pub bin_node_: OpIndex,
    pub select_: OpIndex,
    pub select_op_: SelectOperator,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
}

pub static ConditionalSelectGen_u32_usize_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_u32_usize_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_u32_usize_vtable {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_usize_f64_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_usize_f64) -> OpIndex,
    pub Is32: unsafe fn(*const ConditionalSelectGen_usize_f64) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_usize_f64 {
    pub vptr: *const rt::Table,
    pub m_: *mut BufferedRawMachineAssemblerTester_f64,
    pub config_: GraphConfig,
    pub cmpw_: CompareWrapper,
    pub binw_: IntBinopWrapper_usize,
    pub bin_node_: OpIndex,
    pub select_: OpIndex,
    pub select_op_: SelectOperator,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
}

pub static ConditionalSelectGen_usize_f64_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_usize_f64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_usize_f64_vtable {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_usize_f32_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_usize_f32) -> OpIndex,
    pub Is32: unsafe fn(*const ConditionalSelectGen_usize_f32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_usize_f32 {
    pub vptr: *const rt::Table,
    pub m_: *mut BufferedRawMachineAssemblerTester_f32,
    pub config_: GraphConfig,
    pub cmpw_: CompareWrapper,
    pub binw_: IntBinopWrapper_usize,
    pub bin_node_: OpIndex,
    pub select_: OpIndex,
    pub select_op_: SelectOperator,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
}

pub static ConditionalSelectGen_usize_f32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_usize_f32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_usize_f32_vtable {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_usize_u32_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_usize_u32) -> OpIndex,
    pub Is32: unsafe fn(*const ConditionalSelectGen_usize_u32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_usize_u32 {
    pub vptr: *const rt::Table,
    pub m_: *mut BufferedRawMachineAssemblerTester_u32,
    pub config_: GraphConfig,
    pub cmpw_: CompareWrapper,
    pub binw_: IntBinopWrapper_usize,
    pub bin_node_: OpIndex,
    pub select_: OpIndex,
    pub select_op_: SelectOperator,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
}

pub static ConditionalSelectGen_usize_u32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_usize_u32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_usize_u32_vtable {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_usize_usize_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_usize_usize) -> OpIndex,
    pub Is32: unsafe fn(*const ConditionalSelectGen_usize_usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_usize_usize {
    pub vptr: *const rt::Table,
    pub m_: *mut BufferedRawMachineAssemblerTester_usize,
    pub config_: GraphConfig,
    pub cmpw_: CompareWrapper,
    pub binw_: IntBinopWrapper_usize,
    pub bin_node_: OpIndex,
    pub select_: OpIndex,
    pub select_op_: SelectOperator,
    pub blocka_: *mut Block,
    pub blockb_: *mut Block,
}

pub static ConditionalSelectGen_usize_usize_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGen_usize_usize_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGen_usize_usize_vtable {
            AddBinopUse: |p0| rt::pure_virtual(),
            Is32: |p0| rt::pure_virtual(),
        },
    },));

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_f64,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_f64_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_u32::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
        }
    }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_f32,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_f32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_u32::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
        }
    }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_u32,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_u32::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
        }
    }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_usize,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_usize_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_u32::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
        }
    }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_f64,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_f64_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_usize::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
        }
    }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_f32,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_f32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_usize::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
        }
    }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_u32,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_usize::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
        }
    }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_usize,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_usize_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_usize::new(bin_op),
            bin_node_: OpIndex::new(),
            select_: OpIndex::new(),
            select_op_: 0,
            blocka_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
            blockb_: Assembler_LoadStoreSimplificationReducer::NewBlock(
                &raw mut (*m).base.base_Assembler_LoadStoreSimplificationReducer,
            ),
        }
    }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn BuildGraph(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::CompareAndSelect(this, select_op, lhs, rhs, tval, fval);
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester_f64::Return(Self::m(this), Self::select(this));
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester_f64::Return(
                    Self::m(this),
                    UInt32ConditionalSelectGen_f64::AddBinopUse(this as *mut UInt32ConditionalSelectGen_f64),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester_f64::Return(Self::m(this), Self::AddBranchAndUse(this));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn BuildGraph(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::CompareAndSelect(this, select_op, lhs, rhs, tval, fval);
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester_f32::Return(Self::m(this), Self::select(this));
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester_f32::Return(
                    Self::m(this),
                    UInt32ConditionalSelectGen_f32::AddBinopUse(this as *mut UInt32ConditionalSelectGen_f32),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester_f32::Return(Self::m(this), Self::AddBranchAndUse(this));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn BuildGraph(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::CompareAndSelect(this, select_op, lhs, rhs, tval, fval);
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester_u32::Return(Self::m(this), Self::select(this));
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester_u32::Return(
                    Self::m(this),
                    UInt32ConditionalSelectGen_u32::AddBinopUse(this as *mut UInt32ConditionalSelectGen_u32),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester_u32::Return(Self::m(this), Self::AddBranchAndUse(this));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn BuildGraph(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::CompareAndSelect(this, select_op, lhs, rhs, tval, fval);
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester_usize::Return(Self::m(this), Self::select(this));
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester_usize::Return(
                    Self::m(this),
                    UInt32ConditionalSelectGen_usize::AddBinopUse(this as *mut UInt32ConditionalSelectGen_usize),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester_usize::Return(Self::m(this), Self::AddBranchAndUse(this));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn BuildGraph(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::CompareAndSelect(this, select_op, lhs, rhs, tval, fval);
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester_f64::Return(Self::m(this), Self::select(this));
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester_f64::Return(
                    Self::m(this),
                    UInt64ConditionalSelectGen_f64::AddBinopUse(this as *mut UInt64ConditionalSelectGen_f64),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester_f64::Return(Self::m(this), Self::AddBranchAndUse(this));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn BuildGraph(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::CompareAndSelect(this, select_op, lhs, rhs, tval, fval);
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester_f32::Return(Self::m(this), Self::select(this));
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester_f32::Return(
                    Self::m(this),
                    UInt64ConditionalSelectGen_f32::AddBinopUse(this as *mut UInt64ConditionalSelectGen_f32),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester_f32::Return(Self::m(this), Self::AddBranchAndUse(this));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn BuildGraph(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::CompareAndSelect(this, select_op, lhs, rhs, tval, fval);
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester_u32::Return(Self::m(this), Self::select(this));
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester_u32::Return(
                    Self::m(this),
                    UInt64ConditionalSelectGen_u32::AddBinopUse(this as *mut UInt64ConditionalSelectGen_u32),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester_u32::Return(Self::m(this), Self::AddBranchAndUse(this));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn BuildGraph(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        Self::CompareAndSelect(this, select_op, lhs, rhs, tval, fval);
        match Self::config(this) {
            kOneUse => {
                BufferedRawMachineAssemblerTester_usize::Return(Self::m(this), Self::select(this));
            }
            kTwoUsesOneBlock => {
                BufferedRawMachineAssemblerTester_usize::Return(
                    Self::m(this),
                    UInt64ConditionalSelectGen_usize::AddBinopUse(this as *mut UInt64ConditionalSelectGen_usize),
                );
            }
            kTwoUsesTwoBlocks => {
                BufferedRawMachineAssemblerTester_usize::Return(Self::m(this), Self::AddBranchAndUse(this));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt32ConditionalSelectGen_f64::Is32(this as *const UInt32ConditionalSelectGen_f64) {
            AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Word64Constant(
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
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt32ConditionalSelectGen_f32::Is32(this as *const UInt32ConditionalSelectGen_f32) {
            AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Word64Constant(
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
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt32ConditionalSelectGen_u32::Is32(this as *const UInt32ConditionalSelectGen_u32) {
            AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Word64Constant(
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
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt32ConditionalSelectGen_usize::Is32(this as *const UInt32ConditionalSelectGen_usize) {
            AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Word64Constant(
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
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt64ConditionalSelectGen_f64::Is32(this as *const UInt64ConditionalSelectGen_f64) {
            AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Word64Constant(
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
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt64ConditionalSelectGen_f32::Is32(this as *const UInt64ConditionalSelectGen_f32) {
            AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Word64Constant(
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
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt64ConditionalSelectGen_u32::Is32(this as *const UInt64ConditionalSelectGen_u32) {
            AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Word64Constant(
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
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) {
        let zero: OpIndex = if UInt64ConditionalSelectGen_usize::Is32(this as *const UInt64ConditionalSelectGen_usize) {
            AssemblerOpInterface_2b4a::Word32Constant(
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
            AssemblerOpInterface_2b4a::Word64Constant(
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
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_SelectOp_const(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V_Word32::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface_2b4a::Float32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(Self::select(this)),
                    ConstOrV_Float32_f32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface_2b4a::Float64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(Self::select(this)),
                    ConstOrV_Float64_f64::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface_2b4a::Int32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(Self::select(this)),
                    ConstOrV_Word32_u32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface_2b4a::Int64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(Self::select(this)),
                    ConstOrV_Word64_usize::new_OpIndex(cond_second_input),
                );
            }
            _ => {}
        }
        AssemblerOpInterface_2b4a::Branch(
            &raw mut (*Self::m(this))
                .base
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt32ConditionalSelectGen_f64::AddBinopUse(this as *mut UInt32ConditionalSelectGen_f64);
        BufferedRawMachineAssemblerTester_f64::Return(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_SelectOp_const(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V_Word32::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface_2b4a::Float32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(Self::select(this)),
                    ConstOrV_Float32_f32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface_2b4a::Float64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(Self::select(this)),
                    ConstOrV_Float64_f64::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface_2b4a::Int32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(Self::select(this)),
                    ConstOrV_Word32_u32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface_2b4a::Int64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(Self::select(this)),
                    ConstOrV_Word64_usize::new_OpIndex(cond_second_input),
                );
            }
            _ => {}
        }
        AssemblerOpInterface_2b4a::Branch(
            &raw mut (*Self::m(this))
                .base
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt32ConditionalSelectGen_f32::AddBinopUse(this as *mut UInt32ConditionalSelectGen_f32);
        BufferedRawMachineAssemblerTester_f32::Return(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_SelectOp_const(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V_Word32::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface_2b4a::Float32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(Self::select(this)),
                    ConstOrV_Float32_f32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface_2b4a::Float64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(Self::select(this)),
                    ConstOrV_Float64_f64::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface_2b4a::Int32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(Self::select(this)),
                    ConstOrV_Word32_u32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface_2b4a::Int64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(Self::select(this)),
                    ConstOrV_Word64_usize::new_OpIndex(cond_second_input),
                );
            }
            _ => {}
        }
        AssemblerOpInterface_2b4a::Branch(
            &raw mut (*Self::m(this))
                .base
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt32ConditionalSelectGen_u32::AddBinopUse(this as *mut UInt32ConditionalSelectGen_u32);
        BufferedRawMachineAssemblerTester_u32::Return(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_SelectOp_const(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V_Word32::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface_2b4a::Float32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(Self::select(this)),
                    ConstOrV_Float32_f32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface_2b4a::Float64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(Self::select(this)),
                    ConstOrV_Float64_f64::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface_2b4a::Int32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(Self::select(this)),
                    ConstOrV_Word32_u32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface_2b4a::Int64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(Self::select(this)),
                    ConstOrV_Word64_usize::new_OpIndex(cond_second_input),
                );
            }
            _ => {}
        }
        AssemblerOpInterface_2b4a::Branch(
            &raw mut (*Self::m(this))
                .base
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt32ConditionalSelectGen_usize::AddBinopUse(this as *mut UInt32ConditionalSelectGen_usize);
        BufferedRawMachineAssemblerTester_usize::Return(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_SelectOp_const(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V_Word32::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface_2b4a::Float32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(Self::select(this)),
                    ConstOrV_Float32_f32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface_2b4a::Float64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(Self::select(this)),
                    ConstOrV_Float64_f64::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface_2b4a::Int32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(Self::select(this)),
                    ConstOrV_Word32_u32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface_2b4a::Int64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(Self::select(this)),
                    ConstOrV_Word64_usize::new_OpIndex(cond_second_input),
                );
            }
            _ => {}
        }
        AssemblerOpInterface_2b4a::Branch(
            &raw mut (*Self::m(this))
                .base
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt64ConditionalSelectGen_f64::AddBinopUse(this as *mut UInt64ConditionalSelectGen_f64);
        BufferedRawMachineAssemblerTester_f64::Return(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_SelectOp_const(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V_Word32::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface_2b4a::Float32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(Self::select(this)),
                    ConstOrV_Float32_f32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface_2b4a::Float64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(Self::select(this)),
                    ConstOrV_Float64_f64::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface_2b4a::Int32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(Self::select(this)),
                    ConstOrV_Word32_u32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface_2b4a::Int64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(Self::select(this)),
                    ConstOrV_Word64_usize::new_OpIndex(cond_second_input),
                );
            }
            _ => {}
        }
        AssemblerOpInterface_2b4a::Branch(
            &raw mut (*Self::m(this))
                .base
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt64ConditionalSelectGen_f32::AddBinopUse(this as *mut UInt64ConditionalSelectGen_f32);
        BufferedRawMachineAssemblerTester_f32::Return(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_SelectOp_const(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V_Word32::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface_2b4a::Float32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(Self::select(this)),
                    ConstOrV_Float32_f32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface_2b4a::Float64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(Self::select(this)),
                    ConstOrV_Float64_f64::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface_2b4a::Int32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(Self::select(this)),
                    ConstOrV_Word32_u32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface_2b4a::Int64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(Self::select(this)),
                    ConstOrV_Word64_usize::new_OpIndex(cond_second_input),
                );
            }
            _ => {}
        }
        AssemblerOpInterface_2b4a::Branch(
            &raw mut (*Self::m(this))
                .base
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt64ConditionalSelectGen_u32::AddBinopUse(this as *mut UInt64ConditionalSelectGen_u32);
        BufferedRawMachineAssemblerTester_u32::Return(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> OpIndex {
        let cond_second_input =
            SelectOp::vtrue(Operation::Cast_SelectOp_const(Assembler_LoadStoreSimplificationReducer::Get(
                &raw const (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
                Self::select(this),
            )))
            .base;
        let mut cond = V_Word32::new();
        match Self::select_op(this) {
            select_operator::kFloat32 => {
                cond = AssemblerOpInterface_2b4a::Float32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(Self::select(this)),
                    ConstOrV_Float32_f32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kFloat64 => {
                cond = AssemblerOpInterface_2b4a::Float64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(Self::select(this)),
                    ConstOrV_Float64_f64::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord32 => {
                cond = AssemblerOpInterface_2b4a::Int32LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(Self::select(this)),
                    ConstOrV_Word32_u32::new_OpIndex(cond_second_input),
                );
            }
            select_operator::kWord64 => {
                cond = AssemblerOpInterface_2b4a::Int64LessThan(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(Self::select(this)),
                    ConstOrV_Word64_usize::new_OpIndex(cond_second_input),
                );
            }
            _ => {}
        }
        AssemblerOpInterface_2b4a::Branch(
            &raw mut (*Self::m(this))
                .base
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            cond,
            Self::blocka(this),
            Self::blockb(this),
            branch_hint::kNone,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blocka(this),
            SourceLocation::CurrentIfDebug(),
        );
        let res: OpIndex = UInt64ConditionalSelectGen_usize::AddBinopUse(this as *mut UInt64ConditionalSelectGen_usize);
        BufferedRawMachineAssemblerTester_usize::Return(Self::m(this), res);
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*Self::m(this)).base.base_Assembler_LoadStoreSimplificationReducer,
            Self::blockb(this),
            SourceLocation::CurrentIfDebug(),
        );
        Self::select(this)
    }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: u32, rhs: u32, tval: f64, fval: f64) -> f64 {
        let bin_node_res: u32 = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: f64 = if UInt32ConditionalSelectGen_f64::Is32(this as *const UInt32ConditionalSelectGen_f64) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) as i32 == kTwoUsesTwoBlocks as i32 && res >= tval {
            return res;
        }
        if Self::config(this) as i32 != kOneUse as i32 {
            res += bin_node_res as f64;
        }
        res
    }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: u32, rhs: u32, tval: f32, fval: f32) -> f32 {
        let bin_node_res: u32 = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: f32 = if UInt32ConditionalSelectGen_f32::Is32(this as *const UInt32ConditionalSelectGen_f32) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) as i32 == kTwoUsesTwoBlocks as i32 && res >= tval {
            return res;
        }
        if Self::config(this) as i32 != kOneUse as i32 {
            res += bin_node_res as f32;
        }
        res
    }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: u32, rhs: u32, tval: u32, fval: u32) -> u32 {
        let bin_node_res: u32 = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: u32 = if UInt32ConditionalSelectGen_u32::Is32(this as *const UInt32ConditionalSelectGen_u32) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) as i32 == kTwoUsesTwoBlocks as i32 && res >= tval {
            return res;
        }
        if Self::config(this) as i32 != kOneUse as i32 {
            res = res.wrapping_add(bin_node_res);
        }
        res
    }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: u32, rhs: u32, tval: usize, fval: usize) -> usize {
        let bin_node_res: u32 = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: usize = if UInt32ConditionalSelectGen_usize::Is32(this as *const UInt32ConditionalSelectGen_usize)
        {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) as i32 == kTwoUsesTwoBlocks as i32 && res >= tval {
            return res;
        }
        if Self::config(this) as i32 != kOneUse as i32 {
            res = res.wrapping_add(bin_node_res as usize);
        }
        res
    }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: usize, rhs: usize, tval: f64, fval: f64) -> f64 {
        let bin_node_res: usize = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: f64 = if UInt64ConditionalSelectGen_f64::Is32(this as *const UInt64ConditionalSelectGen_f64) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) as i32 == kTwoUsesTwoBlocks as i32 && res >= tval {
            return res;
        }
        if Self::config(this) as i32 != kOneUse as i32 {
            res += bin_node_res as f64;
        }
        res
    }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: usize, rhs: usize, tval: f32, fval: f32) -> f32 {
        let bin_node_res: usize = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: f32 = if UInt64ConditionalSelectGen_f32::Is32(this as *const UInt64ConditionalSelectGen_f32) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) as i32 == kTwoUsesTwoBlocks as i32 && res >= tval {
            return res;
        }
        if Self::config(this) as i32 != kOneUse as i32 {
            res += bin_node_res as f32;
        }
        res
    }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: usize, rhs: usize, tval: u32, fval: u32) -> u32 {
        let bin_node_res: usize = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: u32 = if UInt64ConditionalSelectGen_u32::Is32(this as *const UInt64ConditionalSelectGen_u32) {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) as i32 == kTwoUsesTwoBlocks as i32 && res >= tval {
            return res;
        }
        if Self::config(this) as i32 != kOneUse as i32 {
            res = res.wrapping_add(bin_node_res as u32);
        }
        res
    }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: usize, rhs: usize, tval: usize, fval: usize) -> usize {
        let bin_node_res: usize = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: usize = if UInt64ConditionalSelectGen_usize::Is32(this as *const UInt64ConditionalSelectGen_usize)
        {
            if (*Self::cmpw(this)).Int32Compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).Int64Compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if Self::config(this) as i32 == kTwoUsesTwoBlocks as i32 && res >= tval {
            return res;
        }
        if Self::config(this) as i32 != kOneUse as i32 {
            res = res.wrapping_add(bin_node_res);
        }
        res
    }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn m(this: *mut Self) -> *mut BufferedRawMachineAssemblerTester_f64 { (*this).m_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn m(this: *mut Self) -> *mut BufferedRawMachineAssemblerTester_f32 { (*this).m_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn m(this: *mut Self) -> *mut BufferedRawMachineAssemblerTester_u32 { (*this).m_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn m(this: *mut Self) -> *mut BufferedRawMachineAssemblerTester_usize { (*this).m_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn m(this: *mut Self) -> *mut BufferedRawMachineAssemblerTester_f64 { (*this).m_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn m(this: *mut Self) -> *mut BufferedRawMachineAssemblerTester_f32 { (*this).m_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn m(this: *mut Self) -> *mut BufferedRawMachineAssemblerTester_u32 { (*this).m_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn m(this: *mut Self) -> *mut BufferedRawMachineAssemblerTester_usize { (*this).m_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn config(this: *const Self) -> GraphConfig { (*this).config_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn config(this: *const Self) -> GraphConfig { (*this).config_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn config(this: *const Self) -> GraphConfig { (*this).config_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn config(this: *const Self) -> GraphConfig { (*this).config_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn config(this: *const Self) -> GraphConfig { (*this).config_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn config(this: *const Self) -> GraphConfig { (*this).config_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn config(this: *const Self) -> GraphConfig { (*this).config_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn config(this: *const Self) -> GraphConfig { (*this).config_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn binw(this: *mut Self) -> *mut IntBinopWrapper_u32 { &raw mut (*this).binw_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn binw(this: *mut Self) -> *mut IntBinopWrapper_u32 { &raw mut (*this).binw_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn binw(this: *mut Self) -> *mut IntBinopWrapper_u32 { &raw mut (*this).binw_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn binw(this: *mut Self) -> *mut IntBinopWrapper_u32 { &raw mut (*this).binw_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn binw(this: *mut Self) -> *mut IntBinopWrapper_usize { &raw mut (*this).binw_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn binw(this: *mut Self) -> *mut IntBinopWrapper_usize { &raw mut (*this).binw_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn binw(this: *mut Self) -> *mut IntBinopWrapper_usize { &raw mut (*this).binw_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn binw(this: *mut Self) -> *mut IntBinopWrapper_usize { &raw mut (*this).binw_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn cmpw(this: *mut Self) -> *mut CompareWrapper { &raw mut (*this).cmpw_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn cmpw(this: *mut Self) -> *mut CompareWrapper { &raw mut (*this).cmpw_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn cmpw(this: *mut Self) -> *mut CompareWrapper { &raw mut (*this).cmpw_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn cmpw(this: *mut Self) -> *mut CompareWrapper { &raw mut (*this).cmpw_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn cmpw(this: *mut Self) -> *mut CompareWrapper { &raw mut (*this).cmpw_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn cmpw(this: *mut Self) -> *mut CompareWrapper { &raw mut (*this).cmpw_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn cmpw(this: *mut Self) -> *mut CompareWrapper { &raw mut (*this).cmpw_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn cmpw(this: *mut Self) -> *mut CompareWrapper { &raw mut (*this).cmpw_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn select(this: *const Self) -> OpIndex { (*this).select_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn select(this: *const Self) -> OpIndex { (*this).select_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn select(this: *const Self) -> OpIndex { (*this).select_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn select(this: *const Self) -> OpIndex { (*this).select_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn select(this: *const Self) -> OpIndex { (*this).select_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn select(this: *const Self) -> OpIndex { (*this).select_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn select(this: *const Self) -> OpIndex { (*this).select_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn select(this: *const Self) -> OpIndex { (*this).select_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn select_op(this: *const Self) -> SelectOperator { (*this).select_op_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn select_op(this: *const Self) -> SelectOperator { (*this).select_op_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn select_op(this: *const Self) -> SelectOperator { (*this).select_op_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn select_op(this: *const Self) -> SelectOperator { (*this).select_op_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn select_op(this: *const Self) -> SelectOperator { (*this).select_op_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn select_op(this: *const Self) -> SelectOperator { (*this).select_op_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn select_op(this: *const Self) -> SelectOperator { (*this).select_op_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn select_op(this: *const Self) -> SelectOperator { (*this).select_op_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> OpIndex { (*this).bin_node_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> OpIndex { (*this).bin_node_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> OpIndex { (*this).bin_node_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> OpIndex { (*this).bin_node_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> OpIndex { (*this).bin_node_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> OpIndex { (*this).bin_node_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> OpIndex { (*this).bin_node_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> OpIndex { (*this).bin_node_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb_ }
}

impl ConditionalSelectGen_u32_f64 {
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
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word64(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Float32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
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

impl ConditionalSelectGen_u32_f32 {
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
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word64(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Float32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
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

impl ConditionalSelectGen_u32_u32 {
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
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word64(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Float32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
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

impl ConditionalSelectGen_u32_usize {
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
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word64(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Float32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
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

impl ConditionalSelectGen_usize_f64 {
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
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word64(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Float32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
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

impl ConditionalSelectGen_usize_f32 {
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
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word64(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Float32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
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

impl ConditionalSelectGen_usize_u32 {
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
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word64(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Float32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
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

impl ConditionalSelectGen_usize_usize {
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
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Word64(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::Float32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                );
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Select(
                    &raw mut (*Self::m(this))
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(cond),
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
pub struct UInt32ConditionalSelectGen_f64_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt32ConditionalSelectGen_f64) -> OpIndex,
    pub Is32: unsafe fn(*const UInt32ConditionalSelectGen_f64) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_f64 {
    pub base: ConditionalSelectGen_u32_f64,
}

pub static UInt32ConditionalSelectGen_f64_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_f64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_f64_vtable {
            AddBinopUse: UInt32ConditionalSelectGen_f64::AddBinopUse,
            Is32: UInt32ConditionalSelectGen_f64::Is32,
        },
    },));

impl UInt32ConditionalSelectGen_f64 {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester_f64,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_u32_f64::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_f32_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt32ConditionalSelectGen_f32) -> OpIndex,
    pub Is32: unsafe fn(*const UInt32ConditionalSelectGen_f32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_f32 {
    pub base: ConditionalSelectGen_u32_f32,
}

pub static UInt32ConditionalSelectGen_f32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_f32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_f32_vtable {
            AddBinopUse: UInt32ConditionalSelectGen_f32::AddBinopUse,
            Is32: UInt32ConditionalSelectGen_f32::Is32,
        },
    },));

impl UInt32ConditionalSelectGen_f32 {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester_f32,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_u32_f32::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_u32_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt32ConditionalSelectGen_u32) -> OpIndex,
    pub Is32: unsafe fn(*const UInt32ConditionalSelectGen_u32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_u32 {
    pub base: ConditionalSelectGen_u32_u32,
}

pub static UInt32ConditionalSelectGen_u32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_u32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_u32_vtable {
            AddBinopUse: UInt32ConditionalSelectGen_u32::AddBinopUse,
            Is32: UInt32ConditionalSelectGen_u32::Is32,
        },
    },));

impl UInt32ConditionalSelectGen_u32 {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester_u32,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_u32_u32::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_u32_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_usize_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt32ConditionalSelectGen_usize) -> OpIndex,
    pub Is32: unsafe fn(*const UInt32ConditionalSelectGen_usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_usize {
    pub base: ConditionalSelectGen_u32_usize,
}

pub static UInt32ConditionalSelectGen_usize_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_usize_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_usize_vtable {
            AddBinopUse: UInt32ConditionalSelectGen_usize::AddBinopUse,
            Is32: UInt32ConditionalSelectGen_usize::Is32,
        },
    },));

impl UInt32ConditionalSelectGen_usize {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester_usize,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_u32_usize::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_usize_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl UInt32ConditionalSelectGen_f64 {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> OpIndex {
        let m: *mut BufferedRawMachineAssemblerTester_f64 =
            ConditionalSelectGen_u32_f64::m(this as *mut ConditionalSelectGen_u32_f64);
        match ConditionalSelectGen_u32_f64::select_op(this as *const ConditionalSelectGen_u32_f64) {
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Float32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(ConditionalSelectGen_u32_f64::select(
                        this as *const ConditionalSelectGen_u32_f64,
                    )),
                    ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_2b4a::ChangeUint32ToFloat32(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_f64::bin_node(
                            this as *const ConditionalSelectGen_u32_f64,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Float64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(ConditionalSelectGen_u32_f64::select(
                        this as *const ConditionalSelectGen_u32_f64,
                    )),
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_2b4a::ChangeUint32ToFloat64(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_f64::bin_node(
                            this as *const ConditionalSelectGen_u32_f64,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kWord32 => {
                return AssemblerOpInterface_2b4a::Word32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_f64::select(
                        this as *const ConditionalSelectGen_u32_f64,
                    )),
                    ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_f64::bin_node(
                        this as *const ConditionalSelectGen_u32_f64,
                    )),
                )
                .base;
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Word64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_u32_f64::select(
                        this as *const ConditionalSelectGen_u32_f64,
                    )),
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2b4a::ChangeUint32ToUint64(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_f64::bin_node(
                            this as *const ConditionalSelectGen_u32_f64,
                        )),
                    )),
                )
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl UInt32ConditionalSelectGen_f32 {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> OpIndex {
        let m: *mut BufferedRawMachineAssemblerTester_f32 =
            ConditionalSelectGen_u32_f32::m(this as *mut ConditionalSelectGen_u32_f32);
        match ConditionalSelectGen_u32_f32::select_op(this as *const ConditionalSelectGen_u32_f32) {
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Float32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(ConditionalSelectGen_u32_f32::select(
                        this as *const ConditionalSelectGen_u32_f32,
                    )),
                    ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_2b4a::ChangeUint32ToFloat32(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_f32::bin_node(
                            this as *const ConditionalSelectGen_u32_f32,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Float64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(ConditionalSelectGen_u32_f32::select(
                        this as *const ConditionalSelectGen_u32_f32,
                    )),
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_2b4a::ChangeUint32ToFloat64(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_f32::bin_node(
                            this as *const ConditionalSelectGen_u32_f32,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kWord32 => {
                return AssemblerOpInterface_2b4a::Word32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_f32::select(
                        this as *const ConditionalSelectGen_u32_f32,
                    )),
                    ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_f32::bin_node(
                        this as *const ConditionalSelectGen_u32_f32,
                    )),
                )
                .base;
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Word64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_u32_f32::select(
                        this as *const ConditionalSelectGen_u32_f32,
                    )),
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2b4a::ChangeUint32ToUint64(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_f32::bin_node(
                            this as *const ConditionalSelectGen_u32_f32,
                        )),
                    )),
                )
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl UInt32ConditionalSelectGen_u32 {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> OpIndex {
        let m: *mut BufferedRawMachineAssemblerTester_u32 =
            ConditionalSelectGen_u32_u32::m(this as *mut ConditionalSelectGen_u32_u32);
        match ConditionalSelectGen_u32_u32::select_op(this as *const ConditionalSelectGen_u32_u32) {
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Float32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(ConditionalSelectGen_u32_u32::select(
                        this as *const ConditionalSelectGen_u32_u32,
                    )),
                    ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_2b4a::ChangeUint32ToFloat32(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_u32::bin_node(
                            this as *const ConditionalSelectGen_u32_u32,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Float64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(ConditionalSelectGen_u32_u32::select(
                        this as *const ConditionalSelectGen_u32_u32,
                    )),
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_2b4a::ChangeUint32ToFloat64(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_u32::bin_node(
                            this as *const ConditionalSelectGen_u32_u32,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kWord32 => {
                return AssemblerOpInterface_2b4a::Word32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_u32::select(
                        this as *const ConditionalSelectGen_u32_u32,
                    )),
                    ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_u32::bin_node(
                        this as *const ConditionalSelectGen_u32_u32,
                    )),
                )
                .base;
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Word64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_u32_u32::select(
                        this as *const ConditionalSelectGen_u32_u32,
                    )),
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2b4a::ChangeUint32ToUint64(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_u32::bin_node(
                            this as *const ConditionalSelectGen_u32_u32,
                        )),
                    )),
                )
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl UInt32ConditionalSelectGen_usize {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> OpIndex {
        let m: *mut BufferedRawMachineAssemblerTester_usize =
            ConditionalSelectGen_u32_usize::m(this as *mut ConditionalSelectGen_u32_usize);
        match ConditionalSelectGen_u32_usize::select_op(this as *const ConditionalSelectGen_u32_usize) {
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Float32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(ConditionalSelectGen_u32_usize::select(
                        this as *const ConditionalSelectGen_u32_usize,
                    )),
                    ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_2b4a::ChangeUint32ToFloat32(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_usize::bin_node(
                            this as *const ConditionalSelectGen_u32_usize,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Float64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(ConditionalSelectGen_u32_usize::select(
                        this as *const ConditionalSelectGen_u32_usize,
                    )),
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_2b4a::ChangeUint32ToFloat64(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_usize::bin_node(
                            this as *const ConditionalSelectGen_u32_usize,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kWord32 => {
                return AssemblerOpInterface_2b4a::Word32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_usize::select(
                        this as *const ConditionalSelectGen_u32_usize,
                    )),
                    ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_usize::bin_node(
                        this as *const ConditionalSelectGen_u32_usize,
                    )),
                )
                .base;
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Word64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_u32_usize::select(
                        this as *const ConditionalSelectGen_u32_usize,
                    )),
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2b4a::ChangeUint32ToUint64(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_u32_usize::bin_node(
                            this as *const ConditionalSelectGen_u32_usize,
                        )),
                    )),
                )
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl UInt32ConditionalSelectGen_f64 {
    #[inline]
    pub unsafe fn Is32(this: *const Self) -> bool { true }
}

impl UInt32ConditionalSelectGen_f32 {
    #[inline]
    pub unsafe fn Is32(this: *const Self) -> bool { true }
}

impl UInt32ConditionalSelectGen_u32 {
    #[inline]
    pub unsafe fn Is32(this: *const Self) -> bool { true }
}

impl UInt32ConditionalSelectGen_usize {
    #[inline]
    pub unsafe fn Is32(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_f64_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt64ConditionalSelectGen_f64) -> OpIndex,
    pub Is32: unsafe fn(*const UInt64ConditionalSelectGen_f64) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_f64 {
    pub base: ConditionalSelectGen_usize_f64,
}

pub static UInt64ConditionalSelectGen_f64_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_f64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_f64_vtable {
            AddBinopUse: UInt64ConditionalSelectGen_f64::AddBinopUse,
            Is32: UInt64ConditionalSelectGen_f64::Is32,
        },
    },));

impl UInt64ConditionalSelectGen_f64 {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester_f64,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_usize_f64::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_f32_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt64ConditionalSelectGen_f32) -> OpIndex,
    pub Is32: unsafe fn(*const UInt64ConditionalSelectGen_f32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_f32 {
    pub base: ConditionalSelectGen_usize_f32,
}

pub static UInt64ConditionalSelectGen_f32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_f32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_f32_vtable {
            AddBinopUse: UInt64ConditionalSelectGen_f32::AddBinopUse,
            Is32: UInt64ConditionalSelectGen_f32::Is32,
        },
    },));

impl UInt64ConditionalSelectGen_f32 {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester_f32,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_usize_f32::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_u32_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt64ConditionalSelectGen_u32) -> OpIndex,
    pub Is32: unsafe fn(*const UInt64ConditionalSelectGen_u32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_u32 {
    pub base: ConditionalSelectGen_usize_u32,
}

pub static UInt64ConditionalSelectGen_u32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_u32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_u32_vtable {
            AddBinopUse: UInt64ConditionalSelectGen_u32::AddBinopUse,
            Is32: UInt64ConditionalSelectGen_u32::Is32,
        },
    },));

impl UInt64ConditionalSelectGen_u32 {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester_u32,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_usize_u32::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_u32_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_usize_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt64ConditionalSelectGen_usize) -> OpIndex,
    pub Is32: unsafe fn(*const UInt64ConditionalSelectGen_usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_usize {
    pub base: ConditionalSelectGen_usize_usize,
}

pub static UInt64ConditionalSelectGen_usize_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_usize_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_usize_vtable {
            AddBinopUse: UInt64ConditionalSelectGen_usize::AddBinopUse,
            Is32: UInt64ConditionalSelectGen_usize::Is32,
        },
    },));

impl UInt64ConditionalSelectGen_usize {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester_usize,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_usize_usize::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_usize_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl UInt64ConditionalSelectGen_f64 {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> OpIndex {
        let m: *mut BufferedRawMachineAssemblerTester_f64 =
            ConditionalSelectGen_usize_f64::m(this as *mut ConditionalSelectGen_usize_f64);
        match ConditionalSelectGen_usize_f64::select_op(this as *const ConditionalSelectGen_usize_f64) {
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Float32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(ConditionalSelectGen_usize_f64::select(
                        this as *const ConditionalSelectGen_usize_f64,
                    )),
                    ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_2b4a::ChangeUint64ToFloat32(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_f64::bin_node(
                            this as *const ConditionalSelectGen_usize_f64,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Float64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(ConditionalSelectGen_usize_f64::select(
                        this as *const ConditionalSelectGen_usize_f64,
                    )),
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_2b4a::ChangeUint64ToFloat64(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_f64::bin_node(
                            this as *const ConditionalSelectGen_usize_f64,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kWord32 => {
                return AssemblerOpInterface_2b4a::Word32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_usize_f64::select(
                        this as *const ConditionalSelectGen_usize_f64,
                    )),
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::TruncateWord64ToWord32(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_f64::bin_node(
                            this as *const ConditionalSelectGen_usize_f64,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Word64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_f64::select(
                        this as *const ConditionalSelectGen_usize_f64,
                    )),
                    ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_f64::bin_node(
                        this as *const ConditionalSelectGen_usize_f64,
                    )),
                )
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl UInt64ConditionalSelectGen_f32 {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> OpIndex {
        let m: *mut BufferedRawMachineAssemblerTester_f32 =
            ConditionalSelectGen_usize_f32::m(this as *mut ConditionalSelectGen_usize_f32);
        match ConditionalSelectGen_usize_f32::select_op(this as *const ConditionalSelectGen_usize_f32) {
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Float32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(ConditionalSelectGen_usize_f32::select(
                        this as *const ConditionalSelectGen_usize_f32,
                    )),
                    ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_2b4a::ChangeUint64ToFloat32(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_f32::bin_node(
                            this as *const ConditionalSelectGen_usize_f32,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Float64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(ConditionalSelectGen_usize_f32::select(
                        this as *const ConditionalSelectGen_usize_f32,
                    )),
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_2b4a::ChangeUint64ToFloat64(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_f32::bin_node(
                            this as *const ConditionalSelectGen_usize_f32,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kWord32 => {
                return AssemblerOpInterface_2b4a::Word32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_usize_f32::select(
                        this as *const ConditionalSelectGen_usize_f32,
                    )),
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::TruncateWord64ToWord32(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_f32::bin_node(
                            this as *const ConditionalSelectGen_usize_f32,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Word64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_f32::select(
                        this as *const ConditionalSelectGen_usize_f32,
                    )),
                    ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_f32::bin_node(
                        this as *const ConditionalSelectGen_usize_f32,
                    )),
                )
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl UInt64ConditionalSelectGen_u32 {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> OpIndex {
        let m: *mut BufferedRawMachineAssemblerTester_u32 =
            ConditionalSelectGen_usize_u32::m(this as *mut ConditionalSelectGen_usize_u32);
        match ConditionalSelectGen_usize_u32::select_op(this as *const ConditionalSelectGen_usize_u32) {
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Float32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(ConditionalSelectGen_usize_u32::select(
                        this as *const ConditionalSelectGen_usize_u32,
                    )),
                    ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_2b4a::ChangeUint64ToFloat32(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_u32::bin_node(
                            this as *const ConditionalSelectGen_usize_u32,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Float64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(ConditionalSelectGen_usize_u32::select(
                        this as *const ConditionalSelectGen_usize_u32,
                    )),
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_2b4a::ChangeUint64ToFloat64(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_u32::bin_node(
                            this as *const ConditionalSelectGen_usize_u32,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kWord32 => {
                return AssemblerOpInterface_2b4a::Word32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_usize_u32::select(
                        this as *const ConditionalSelectGen_usize_u32,
                    )),
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::TruncateWord64ToWord32(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_u32::bin_node(
                            this as *const ConditionalSelectGen_usize_u32,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Word64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_u32::select(
                        this as *const ConditionalSelectGen_usize_u32,
                    )),
                    ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_u32::bin_node(
                        this as *const ConditionalSelectGen_usize_u32,
                    )),
                )
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl UInt64ConditionalSelectGen_usize {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> OpIndex {
        let m: *mut BufferedRawMachineAssemblerTester_usize =
            ConditionalSelectGen_usize_usize::m(this as *mut ConditionalSelectGen_usize_usize);
        match ConditionalSelectGen_usize_usize::select_op(this as *const ConditionalSelectGen_usize_usize) {
            select_operator::kFloat32 => {
                return AssemblerOpInterface_2b4a::Float32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float32_f32::new_OpIndex(ConditionalSelectGen_usize_usize::select(
                        this as *const ConditionalSelectGen_usize_usize,
                    )),
                    ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_2b4a::ChangeUint64ToFloat32(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_usize::bin_node(
                            this as *const ConditionalSelectGen_usize_usize,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kFloat64 => {
                return AssemblerOpInterface_2b4a::Float64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Float64_f64::new_OpIndex(ConditionalSelectGen_usize_usize::select(
                        this as *const ConditionalSelectGen_usize_usize,
                    )),
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_2b4a::ChangeUint64ToFloat64(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_usize::bin_node(
                            this as *const ConditionalSelectGen_usize_usize,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kWord32 => {
                return AssemblerOpInterface_2b4a::Word32Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_OpIndex(ConditionalSelectGen_usize_usize::select(
                        this as *const ConditionalSelectGen_usize_usize,
                    )),
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_2b4a::TruncateWord64ToWord32(
                        &raw mut (*m)
                            .base
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_usize::bin_node(
                            this as *const ConditionalSelectGen_usize_usize,
                        )),
                    )),
                )
                .base;
            }
            select_operator::kWord64 => {
                return AssemblerOpInterface_2b4a::Word64Add(
                    &raw mut (*m)
                        .base
                        .base_Assembler_LoadStoreSimplificationReducer
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_usize::select(
                        this as *const ConditionalSelectGen_usize_usize,
                    )),
                    ConstOrV_Word64_usize::new_OpIndex(ConditionalSelectGen_usize_usize::bin_node(
                        this as *const ConditionalSelectGen_usize_usize,
                    )),
                )
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl UInt64ConditionalSelectGen_f64 {
    #[inline]
    pub unsafe fn Is32(this: *const Self) -> bool { false }
}

impl UInt64ConditionalSelectGen_f32 {
    #[inline]
    pub unsafe fn Is32(this: *const Self) -> bool { false }
}

impl UInt64ConditionalSelectGen_u32 {
    #[inline]
    pub unsafe fn Is32(this: *const Self) -> bool { false }
}

impl UInt64ConditionalSelectGen_usize {
    #[inline]
    pub unsafe fn Is32(this: *const Self) -> bool { false }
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
    pub base: TestWithIsolateAndZone,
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_u32);
                    BufferedRawMachineAssemblerTester_u32::ctor_MachineType_e398(
                        m,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Int32(),
                        MachineType::Int32(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt32ConditionalSelectGen_u32::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester_u32::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_u32::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_u32::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_u32::Parameter(m, 3);
                    ConditionalSelectGen_u32_u32::BuildGraph(
                        &raw mut gen_.base,
                        select_operator::kWord32,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range_4 = ValueHelper::uint32_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint32_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let expected = ConditionalSelectGen_u32_u32::expected(&raw mut gen_.base, a, b, 2, 1);
                            let actual = BufferedRawMachineAssemblerTester_u32::Call_u32_u32_i32_i32(m, a, b, 2, 1);
                            let _cmp = CmpEQImpl_u32_u32(expected, actual);
                            rt::check!(_cmp, V8_Fatal, c"expected == actual");
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c9de);
        string::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word32SelectCombineInt32CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    270,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                270,
            ),
            unique_ptr_c9de::release({
                *t_4.p() = make_unique_4c67();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Word32SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test {
    pub base: TestWithIsolateAndZone,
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_usize);
                    BufferedRawMachineAssemblerTester_usize::ctor_MachineType_0efe(
                        m,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt32ConditionalSelectGen_usize::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester_usize::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_usize::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_usize::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_usize::Parameter(m, 3);
                    ConditionalSelectGen_u32_usize::BuildGraph(
                        &raw mut gen_.base,
                        select_operator::kWord64,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range_4 = ValueHelper::uint32_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint32_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let c: usize = 2;
                            let d: usize = 1;
                            let expected = ConditionalSelectGen_u32_usize::expected(&raw mut gen_.base, a, b, c, d);
                            let actual =
                                BufferedRawMachineAssemblerTester_usize::Call_u32_u32_usize_usize(m, a, b, c, d);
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_426f);
        string::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word64SelectCombineInt32CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    300,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                300,
            ),
            unique_ptr_426f::release({
                *t_4.p() = make_unique_63eb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Word64SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test {
    pub base: TestWithIsolateAndZone,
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_f32);
                    BufferedRawMachineAssemblerTester_f32::ctor_MachineType_5998(
                        m,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Float32(),
                        MachineType::Float32(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt32ConditionalSelectGen_f32::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester_f32::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_f32::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_f32::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_f32::Parameter(m, 3);
                    ConditionalSelectGen_u32_f32::BuildGraph(
                        &raw mut gen_.base,
                        select_operator::kFloat32,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range_4 = ValueHelper::uint32_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint32_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let expected = ConditionalSelectGen_u32_f32::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual = BufferedRawMachineAssemblerTester_f32::Call_u32_u32_f32_f32(m, a, b, 2.0, 1.0);
                            let _cmp = CmpEQImpl_90ae(
                                FloatCompareWrapper_f32::new(expected),
                                FloatCompareWrapper_f32::new(actual),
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ef2d);
        string::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float32SelectCombineInt32CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    332,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                332,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                332,
            ),
            unique_ptr_ef2d::release({
                *t_4.p() = make_unique_3f10();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Float32SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test {
    pub base: TestWithIsolateAndZone,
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_f64);
                    BufferedRawMachineAssemblerTester_f64::ctor_MachineType_424d(
                        m,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        MachineType::Uint32(),
                        MachineType::Uint32(),
                        MachineType::Float64(),
                        MachineType::Float64(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt32ConditionalSelectGen_f64::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester_f64::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_f64::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_f64::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_f64::Parameter(m, 3);
                    ConditionalSelectGen_u32_f64::BuildGraph(
                        &raw mut gen_.base,
                        select_operator::kFloat64,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range_4 = ValueHelper::uint32_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint32_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let expected = ConditionalSelectGen_u32_f64::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual = BufferedRawMachineAssemblerTester_f64::Call_u32_u32_f64_f64(m, a, b, 2.0, 1.0);
                            let _cmp = CmpEQImpl_e87b(
                                FloatCompareWrapper_f64::new(expected),
                                FloatCompareWrapper_f64::new(actual),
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_18f0_218f0);
        string::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float64SelectCombineInt32CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    362,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                362,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                362,
            ),
            __Cr_unique_ptr_18f0_218f0::release({
                *t_4.p() = make_unique_d974();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Float64SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_u32);
                    BufferedRawMachineAssemblerTester_u32::ctor_MachineType_e398(
                        m,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                        MachineType::Int32(),
                        MachineType::Int32(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt64ConditionalSelectGen_u32::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester_u32::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_u32::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_u32::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_u32::Parameter(m, 3);
                    ConditionalSelectGen_usize_u32::BuildGraph(
                        &raw mut gen_.base,
                        select_operator::kWord32,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range_4 = ValueHelper::uint64_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint64_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let expected = ConditionalSelectGen_usize_u32::expected(&raw mut gen_.base, a, b, 2, 1);
                            let actual = BufferedRawMachineAssemblerTester_u32::Call_usize_usize_i32_i32(m, a, b, 2, 1);
                            let _cmp = CmpEQImpl_u32_u32(expected, actual);
                            rt::check!(_cmp, V8_Fatal, c"expected == actual");
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3d16);
        string::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word32SelectCombineInt64CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    403,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                403,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                403,
            ),
            unique_ptr_3d16::release({
                *t_4.p() = __Cr_make_unique_6445_712_e6445();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Word32SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test {
    pub base: TestWithIsolateAndZone,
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_usize);
                    BufferedRawMachineAssemblerTester_usize::ctor_MachineType_0efe(
                        m,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt64ConditionalSelectGen_usize::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester_usize::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_usize::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_usize::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_usize::Parameter(m, 3);
                    ConditionalSelectGen_usize_usize::BuildGraph(
                        &raw mut gen_.base,
                        select_operator::kWord64,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range_4 = ValueHelper::uint64_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint64_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let c: usize = 2;
                            let d: usize = 1;
                            let expected = ConditionalSelectGen_usize_usize::expected(&raw mut gen_.base, a, b, c, d);
                            let actual =
                                BufferedRawMachineAssemblerTester_usize::Call_usize_usize_usize_usize(m, a, b, c, d);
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3fa8);
        string::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word64SelectCombineInt64CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    433,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                433,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                433,
            ),
            unique_ptr_3fa8::release({
                *t_4.p() = make_unique_f17d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Word64SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test {
    pub base: TestWithIsolateAndZone,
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_f32);
                    BufferedRawMachineAssemblerTester_f32::ctor_MachineType_5998(
                        m,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                        MachineType::Float32(),
                        MachineType::Float32(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt64ConditionalSelectGen_f32::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester_f32::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_f32::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_f32::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_f32::Parameter(m, 3);
                    ConditionalSelectGen_usize_f32::BuildGraph(
                        &raw mut gen_.base,
                        select_operator::kFloat32,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range_4 = ValueHelper::uint64_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint64_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let expected = ConditionalSelectGen_usize_f32::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual =
                                BufferedRawMachineAssemblerTester_f32::Call_usize_usize_f32_f32(m, a, b, 2.0, 1.0);
                            let _cmp = CmpEQImpl_90ae(
                                FloatCompareWrapper_f32::new(expected),
                                FloatCompareWrapper_f32::new(actual),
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b7fd_8b7fd);
        string::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float32SelectCombineInt64CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                465,
            ),
            __Cr_unique_ptr_b7fd_8b7fd::release({
                *t_4.p() = make_unique_3ac9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Float32SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test {
    pub base: TestWithIsolateAndZone,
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_f64);
                    BufferedRawMachineAssemblerTester_f64::ctor_MachineType_424d(
                        m,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        MachineType::Uint64(),
                        MachineType::Uint64(),
                        MachineType::Float64(),
                        MachineType::Float64(),
                    );
                    let _m = rt::guard(m);
                    let mut gen_ = UInt64ConditionalSelectGen_f64::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester_f64::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_f64::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_f64::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_f64::Parameter(m, 3);
                    ConditionalSelectGen_usize_f64::BuildGraph(
                        &raw mut gen_.base,
                        select_operator::kFloat64,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range_4 = ValueHelper::uint64_vector();
                    for a in rt::values(range_4.begin(), range_4.end()) {
                        let range_5 = ValueHelper::uint64_vector();
                        for b in rt::values(range_5.begin(), range_5.end()) {
                            let expected = ConditionalSelectGen_usize_f64::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual =
                                BufferedRawMachineAssemblerTester_f64::Call_usize_usize_f64_f64(m, a, b, 2.0, 1.0);
                            let _cmp = CmpEQImpl_e87b(
                                FloatCompareWrapper_f64::new(expected),
                                FloatCompareWrapper_f64::new(actual),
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test_test_info_() {
    *TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_940a_d940a);
        string::ctor_0(t_1.p(), c"TurboshaftSelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float64SelectCombineInt64CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    495,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                495,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                495,
            ),
            __Cr_unique_ptr_940a_d940a::release({
                *t_4.p() = __Cr_make_unique_a288_712_6a288();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTest_Float64SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}
