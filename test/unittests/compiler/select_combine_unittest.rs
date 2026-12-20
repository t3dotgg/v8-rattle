// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/select-combine-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::raw_machine_assembler::{RawMachineAssembler, RawMachineLabel};
use crate::src::copies::base::logging::CmpEQImpl_u32_u32;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::codegen_tester::{
    BufferedRawMachineAssemblerTester_f32, BufferedRawMachineAssemblerTester_f64,
    BufferedRawMachineAssemblerTester_u32, BufferedRawMachineAssemblerTester_usize, CompareWrapper,
    IntBinopWrapper_u32, IntBinopWrapper_usize, RawMachineAssemblerTester_i32, RawMachineAssemblerTester_u32,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_e6b1_4e6b1, make_unique_3e6a, make_unique_5c3f, make_unique_6ead, make_unique_c31b,
    make_unique_d90e, make_unique_e323, make_unique_e3e3, make_unique_f4ee, unique_ptr_0f1b, unique_ptr_1115,
    unique_ptr_8f0e, unique_ptr_e0ac, unique_ptr_e28c, unique_ptr_e570, unique_ptr_eb01,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_90ae, CmpEQImpl_e87b};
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_u32_f64_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_u32_f64) -> *mut Node,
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
    pub bin_node_: *mut Node,
    pub select_: *mut Node,
    pub blocka_: RawMachineLabel,
    pub blockb_: RawMachineLabel,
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

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_u32_f64_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_u32_f32_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_u32_f32) -> *mut Node,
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
    pub bin_node_: *mut Node,
    pub select_: *mut Node,
    pub blocka_: RawMachineLabel,
    pub blockb_: RawMachineLabel,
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

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_u32_f32_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_u32_u32_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_u32_u32) -> *mut Node,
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
    pub bin_node_: *mut Node,
    pub select_: *mut Node,
    pub blocka_: RawMachineLabel,
    pub blockb_: RawMachineLabel,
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

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_u32_u32_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_u32_usize_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_u32_usize) -> *mut Node,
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
    pub bin_node_: *mut Node,
    pub select_: *mut Node,
    pub blocka_: RawMachineLabel,
    pub blockb_: RawMachineLabel,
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

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_u32_usize_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_usize_f64_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_usize_f64) -> *mut Node,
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
    pub bin_node_: *mut Node,
    pub select_: *mut Node,
    pub blocka_: RawMachineLabel,
    pub blockb_: RawMachineLabel,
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

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_usize_f64_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_usize_f32_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_usize_f32) -> *mut Node,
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
    pub bin_node_: *mut Node,
    pub select_: *mut Node,
    pub blocka_: RawMachineLabel,
    pub blockb_: RawMachineLabel,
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

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_usize_f32_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_usize_u32_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_usize_u32) -> *mut Node,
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
    pub bin_node_: *mut Node,
    pub select_: *mut Node,
    pub blocka_: RawMachineLabel,
    pub blockb_: RawMachineLabel,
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

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_usize_u32_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGen_usize_usize_vtable {
    pub AddBinopUse: unsafe fn(*mut ConditionalSelectGen_usize_usize) -> *mut Node,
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
    pub bin_node_: *mut Node,
    pub select_: *mut Node,
    pub blocka_: RawMachineLabel,
    pub blockb_: RawMachineLabel,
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

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const ConditionalSelectGen_usize_usize_VTABLE.0.0.slots as *const rt::Table;
        RawMachineLabel::dtor(&raw mut (*this).blockb_);
        RawMachineLabel::dtor(&raw mut (*this).blocka_);
    }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_f64,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_f64_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_u32::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
        }
    }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_f32,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_f32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_u32::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
        }
    }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_u32,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_u32::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
        }
    }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_usize,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_u32_usize_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_u32::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
        }
    }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_f64,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_f64_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_usize::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
        }
    }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_f32,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_f32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_usize::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
        }
    }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_u32,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_u32_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_usize::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
        }
    }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester_usize,
        c: GraphConfig,
        icmp_op: IrOpcode_Value,
        bin_op: IrOpcode_Value,
    ) -> Self {
        Self {
            vptr: &raw const ConditionalSelectGen_usize_usize_VTABLE.0.0.slots as *const rt::Table,
            m_: m,
            config_: c,
            cmpw_: CompareWrapper::new(icmp_op),
            binw_: IntBinopWrapper_usize::new(bin_op),
            bin_node_: std::ptr::null_mut::<Node>(),
            select_: std::ptr::null_mut::<Node>(),
            blocka_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
            blockb_: RawMachineLabel::new(RawMachineLabel::kNonDeferred),
        }
    }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn BuildGraph(
        this: *mut Self,
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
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
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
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
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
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
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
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
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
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
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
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
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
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
        select_op: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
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
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt32ConditionalSelectGen_f64::Is32(this as *const UInt32ConditionalSelectGen_f64) {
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
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt32ConditionalSelectGen_f32::Is32(this as *const UInt32ConditionalSelectGen_f32) {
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
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt32ConditionalSelectGen_u32::Is32(this as *const UInt32ConditionalSelectGen_u32) {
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
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt32ConditionalSelectGen_usize::Is32(this as *const UInt32ConditionalSelectGen_usize)
        {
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
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt64ConditionalSelectGen_f64::Is32(this as *const UInt64ConditionalSelectGen_f64) {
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
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt64ConditionalSelectGen_f32::Is32(this as *const UInt64ConditionalSelectGen_f32) {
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
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt64ConditionalSelectGen_u32::Is32(this as *const UInt64ConditionalSelectGen_u32) {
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
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn CompareAndSelect(
        this: *mut Self,
        selectop: *const Operator,
        lhs: *mut Node,
        rhs: *mut Node,
        tval: *mut Node,
        fval: *mut Node,
    ) {
        let zero: *mut Node = if UInt64ConditionalSelectGen_usize::Is32(this as *const UInt64ConditionalSelectGen_usize)
        {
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
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> *mut Node {
        let mut cond_op: *const Operator = std::ptr::null::<Operator>();
        match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => {
                cond_op = MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                cond_op = MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                cond_op = MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                cond_op = MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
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
        let res: *mut Node = UInt32ConditionalSelectGen_f64::AddBinopUse(this as *mut UInt32ConditionalSelectGen_f64);
        BufferedRawMachineAssemblerTester_f64::Return(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> *mut Node {
        let mut cond_op: *const Operator = std::ptr::null::<Operator>();
        match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => {
                cond_op = MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                cond_op = MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                cond_op = MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                cond_op = MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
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
        let res: *mut Node = UInt32ConditionalSelectGen_f32::AddBinopUse(this as *mut UInt32ConditionalSelectGen_f32);
        BufferedRawMachineAssemblerTester_f32::Return(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> *mut Node {
        let mut cond_op: *const Operator = std::ptr::null::<Operator>();
        match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => {
                cond_op = MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                cond_op = MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                cond_op = MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                cond_op = MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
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
        let res: *mut Node = UInt32ConditionalSelectGen_u32::AddBinopUse(this as *mut UInt32ConditionalSelectGen_u32);
        BufferedRawMachineAssemblerTester_u32::Return(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> *mut Node {
        let mut cond_op: *const Operator = std::ptr::null::<Operator>();
        match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => {
                cond_op = MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                cond_op = MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                cond_op = MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                cond_op = MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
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
        let res: *mut Node =
            UInt32ConditionalSelectGen_usize::AddBinopUse(this as *mut UInt32ConditionalSelectGen_usize);
        BufferedRawMachineAssemblerTester_usize::Return(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> *mut Node {
        let mut cond_op: *const Operator = std::ptr::null::<Operator>();
        match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => {
                cond_op = MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                cond_op = MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                cond_op = MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                cond_op = MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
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
        let res: *mut Node = UInt64ConditionalSelectGen_f64::AddBinopUse(this as *mut UInt64ConditionalSelectGen_f64);
        BufferedRawMachineAssemblerTester_f64::Return(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> *mut Node {
        let mut cond_op: *const Operator = std::ptr::null::<Operator>();
        match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => {
                cond_op = MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                cond_op = MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                cond_op = MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                cond_op = MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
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
        let res: *mut Node = UInt64ConditionalSelectGen_f32::AddBinopUse(this as *mut UInt64ConditionalSelectGen_f32);
        BufferedRawMachineAssemblerTester_f32::Return(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> *mut Node {
        let mut cond_op: *const Operator = std::ptr::null::<Operator>();
        match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => {
                cond_op = MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                cond_op = MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                cond_op = MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                cond_op = MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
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
        let res: *mut Node = UInt64ConditionalSelectGen_u32::AddBinopUse(this as *mut UInt64ConditionalSelectGen_u32);
        BufferedRawMachineAssemblerTester_u32::Return(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
        Self::select(this)
    }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn AddBranchAndUse(this: *mut Self) -> *mut Node {
        let mut cond_op: *const Operator = std::ptr::null::<Operator>();
        match Node::opcode(Self::select(this)) {
            IrOpcode::kFloat32Select => {
                cond_op = MachineOperatorBuilder::Float32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kFloat64Select => {
                cond_op = MachineOperatorBuilder::Float64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord32Select => {
                cond_op = MachineOperatorBuilder::Int32LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            IrOpcode::kWord64Select => {
                cond_op = MachineOperatorBuilder::Int64LessThan(RawMachineAssembler::machine(
                    &raw mut (*Self::m(this)).base.base_RawMachineAssembler,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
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
        let res: *mut Node =
            UInt64ConditionalSelectGen_usize::AddBinopUse(this as *mut UInt64ConditionalSelectGen_usize);
        BufferedRawMachineAssemblerTester_usize::Return(Self::m(this), res);
        RawMachineAssembler::Bind(&raw mut (*Self::m(this)).base.base_RawMachineAssembler, Self::blockb(this));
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
    pub unsafe fn binw(this: *const Self) -> *const IntBinopWrapper_u32 { &raw const (*this).binw_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn binw(this: *const Self) -> *const IntBinopWrapper_u32 { &raw const (*this).binw_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn binw(this: *const Self) -> *const IntBinopWrapper_u32 { &raw const (*this).binw_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn binw(this: *const Self) -> *const IntBinopWrapper_u32 { &raw const (*this).binw_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn binw(this: *const Self) -> *const IntBinopWrapper_usize { &raw const (*this).binw_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn binw(this: *const Self) -> *const IntBinopWrapper_usize { &raw const (*this).binw_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn binw(this: *const Self) -> *const IntBinopWrapper_usize { &raw const (*this).binw_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn binw(this: *const Self) -> *const IntBinopWrapper_usize { &raw const (*this).binw_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn cmpw(this: *const Self) -> *const CompareWrapper { &raw const (*this).cmpw_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn cmpw(this: *const Self) -> *const CompareWrapper { &raw const (*this).cmpw_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn cmpw(this: *const Self) -> *const CompareWrapper { &raw const (*this).cmpw_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn cmpw(this: *const Self) -> *const CompareWrapper { &raw const (*this).cmpw_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn cmpw(this: *const Self) -> *const CompareWrapper { &raw const (*this).cmpw_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn cmpw(this: *const Self) -> *const CompareWrapper { &raw const (*this).cmpw_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn cmpw(this: *const Self) -> *const CompareWrapper { &raw const (*this).cmpw_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn cmpw(this: *const Self) -> *const CompareWrapper { &raw const (*this).cmpw_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn select(this: *const Self) -> *mut Node { (*this).select_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn select(this: *const Self) -> *mut Node { (*this).select_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn select(this: *const Self) -> *mut Node { (*this).select_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn select(this: *const Self) -> *mut Node { (*this).select_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn select(this: *const Self) -> *mut Node { (*this).select_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn select(this: *const Self) -> *mut Node { (*this).select_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn select(this: *const Self) -> *mut Node { (*this).select_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn select(this: *const Self) -> *mut Node { (*this).select_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> *mut Node { (*this).bin_node_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> *mut Node { (*this).bin_node_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> *mut Node { (*this).bin_node_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> *mut Node { (*this).bin_node_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> *mut Node { (*this).bin_node_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> *mut Node { (*this).bin_node_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> *mut Node { (*this).bin_node_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> *mut Node { (*this).bin_node_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blocka_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blocka_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blocka_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blocka_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blocka_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blocka_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blocka_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blocka_ }
}

impl ConditionalSelectGen_u32_f64 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blockb_ }
}

impl ConditionalSelectGen_u32_f32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blockb_ }
}

impl ConditionalSelectGen_u32_u32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blockb_ }
}

impl ConditionalSelectGen_u32_usize {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blockb_ }
}

impl ConditionalSelectGen_usize_f64 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blockb_ }
}

impl ConditionalSelectGen_usize_f32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blockb_ }
}

impl ConditionalSelectGen_usize_u32 {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blockb_ }
}

impl ConditionalSelectGen_usize_usize {
    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut RawMachineLabel { &raw mut (*this).blockb_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_f64_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt32ConditionalSelectGen_f64) -> *mut Node,
    pub Is32: unsafe fn(*const UInt32ConditionalSelectGen_f64) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_f64 {
    pub base: ConditionalSelectGen_u32_f64,
}

impl rt::Destroy for UInt32ConditionalSelectGen_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt32ConditionalSelectGen_f64) { UInt32ConditionalSelectGen_f64::dtor(this) }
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
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_u32_f64::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionalSelectGen_u32_f64::dtor(this as *mut ConditionalSelectGen_u32_f64);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_f32_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt32ConditionalSelectGen_f32) -> *mut Node,
    pub Is32: unsafe fn(*const UInt32ConditionalSelectGen_f32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_f32 {
    pub base: ConditionalSelectGen_u32_f32,
}

impl rt::Destroy for UInt32ConditionalSelectGen_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt32ConditionalSelectGen_f32) { UInt32ConditionalSelectGen_f32::dtor(this) }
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
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_u32_f32::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionalSelectGen_u32_f32::dtor(this as *mut ConditionalSelectGen_u32_f32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_u32_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt32ConditionalSelectGen_u32) -> *mut Node,
    pub Is32: unsafe fn(*const UInt32ConditionalSelectGen_u32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_u32 {
    pub base: ConditionalSelectGen_u32_u32,
}

impl rt::Destroy for UInt32ConditionalSelectGen_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt32ConditionalSelectGen_u32) { UInt32ConditionalSelectGen_u32::dtor(this) }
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
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_u32_u32::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_u32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionalSelectGen_u32_u32::dtor(this as *mut ConditionalSelectGen_u32_u32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_usize_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt32ConditionalSelectGen_usize) -> *mut Node,
    pub Is32: unsafe fn(*const UInt32ConditionalSelectGen_usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_usize {
    pub base: ConditionalSelectGen_u32_usize,
}

impl rt::Destroy for UInt32ConditionalSelectGen_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt32ConditionalSelectGen_usize) { UInt32ConditionalSelectGen_usize::dtor(this) }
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
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_u32_usize::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt32ConditionalSelectGen_usize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionalSelectGen_u32_usize::dtor(this as *mut ConditionalSelectGen_u32_usize);
    }
}

impl UInt32ConditionalSelectGen_f64 {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> *mut Node {
        let m: *mut BufferedRawMachineAssemblerTester_f64 =
            ConditionalSelectGen_u32_f64::m(this as *mut ConditionalSelectGen_u32_f64);
        let bin_node = ConditionalSelectGen_u32_f64::bin_node(this as *const ConditionalSelectGen_u32_f64);
        let mut bin_node_use: *mut Node = std::ptr::null_mut::<Node>();
        let select = ConditionalSelectGen_u32_f64::select(this as *const ConditionalSelectGen_u32_f64);
        let mut add_op: *const Operator = std::ptr::null::<Operator>();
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
}

impl UInt32ConditionalSelectGen_f32 {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> *mut Node {
        let m: *mut BufferedRawMachineAssemblerTester_f32 =
            ConditionalSelectGen_u32_f32::m(this as *mut ConditionalSelectGen_u32_f32);
        let bin_node = ConditionalSelectGen_u32_f32::bin_node(this as *const ConditionalSelectGen_u32_f32);
        let mut bin_node_use: *mut Node = std::ptr::null_mut::<Node>();
        let select = ConditionalSelectGen_u32_f32::select(this as *const ConditionalSelectGen_u32_f32);
        let mut add_op: *const Operator = std::ptr::null::<Operator>();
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
}

impl UInt32ConditionalSelectGen_u32 {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> *mut Node {
        let m: *mut BufferedRawMachineAssemblerTester_u32 =
            ConditionalSelectGen_u32_u32::m(this as *mut ConditionalSelectGen_u32_u32);
        let bin_node = ConditionalSelectGen_u32_u32::bin_node(this as *const ConditionalSelectGen_u32_u32);
        let mut bin_node_use: *mut Node = std::ptr::null_mut::<Node>();
        let select = ConditionalSelectGen_u32_u32::select(this as *const ConditionalSelectGen_u32_u32);
        let mut add_op: *const Operator = std::ptr::null::<Operator>();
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
}

impl UInt32ConditionalSelectGen_usize {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> *mut Node {
        let m: *mut BufferedRawMachineAssemblerTester_usize =
            ConditionalSelectGen_u32_usize::m(this as *mut ConditionalSelectGen_u32_usize);
        let bin_node = ConditionalSelectGen_u32_usize::bin_node(this as *const ConditionalSelectGen_u32_usize);
        let mut bin_node_use: *mut Node = std::ptr::null_mut::<Node>();
        let select = ConditionalSelectGen_u32_usize::select(this as *const ConditionalSelectGen_u32_usize);
        let mut add_op: *const Operator = std::ptr::null::<Operator>();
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
    pub AddBinopUse: unsafe fn(*mut UInt64ConditionalSelectGen_f64) -> *mut Node,
    pub Is32: unsafe fn(*const UInt64ConditionalSelectGen_f64) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_f64 {
    pub base: ConditionalSelectGen_usize_f64,
}

impl rt::Destroy for UInt64ConditionalSelectGen_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt64ConditionalSelectGen_f64) { UInt64ConditionalSelectGen_f64::dtor(this) }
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
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_usize_f64::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionalSelectGen_usize_f64::dtor(this as *mut ConditionalSelectGen_usize_f64);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_f32_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt64ConditionalSelectGen_f32) -> *mut Node,
    pub Is32: unsafe fn(*const UInt64ConditionalSelectGen_f32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_f32 {
    pub base: ConditionalSelectGen_usize_f32,
}

impl rt::Destroy for UInt64ConditionalSelectGen_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt64ConditionalSelectGen_f32) { UInt64ConditionalSelectGen_f32::dtor(this) }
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
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_usize_f32::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionalSelectGen_usize_f32::dtor(this as *mut ConditionalSelectGen_usize_f32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_u32_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt64ConditionalSelectGen_u32) -> *mut Node,
    pub Is32: unsafe fn(*const UInt64ConditionalSelectGen_u32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_u32 {
    pub base: ConditionalSelectGen_usize_u32,
}

impl rt::Destroy for UInt64ConditionalSelectGen_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt64ConditionalSelectGen_u32) { UInt64ConditionalSelectGen_u32::dtor(this) }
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
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_usize_u32::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_u32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionalSelectGen_usize_u32::dtor(this as *mut ConditionalSelectGen_usize_u32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_usize_vtable {
    pub AddBinopUse: unsafe fn(*mut UInt64ConditionalSelectGen_usize) -> *mut Node,
    pub Is32: unsafe fn(*const UInt64ConditionalSelectGen_usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_usize {
    pub base: ConditionalSelectGen_usize_usize,
}

impl rt::Destroy for UInt64ConditionalSelectGen_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt64ConditionalSelectGen_usize) { UInt64ConditionalSelectGen_usize::dtor(this) }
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
        p3: IrOpcode_Value,
        p4: IrOpcode_Value,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen_usize_usize::new(p1, p2, p3, p4) };
        this.base.vptr = &raw const UInt64ConditionalSelectGen_usize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionalSelectGen_usize_usize::dtor(this as *mut ConditionalSelectGen_usize_usize);
    }
}

impl UInt64ConditionalSelectGen_f64 {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> *mut Node {
        let m: *mut BufferedRawMachineAssemblerTester_f64 =
            ConditionalSelectGen_usize_f64::m(this as *mut ConditionalSelectGen_usize_f64);
        let bin_node = ConditionalSelectGen_usize_f64::bin_node(this as *const ConditionalSelectGen_usize_f64);
        let mut bin_node_use: *mut Node = std::ptr::null_mut::<Node>();
        let select = ConditionalSelectGen_usize_f64::select(this as *const ConditionalSelectGen_usize_f64);
        let mut add_op = std::ptr::null::<Operator>();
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
}

impl UInt64ConditionalSelectGen_f32 {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> *mut Node {
        let m: *mut BufferedRawMachineAssemblerTester_f32 =
            ConditionalSelectGen_usize_f32::m(this as *mut ConditionalSelectGen_usize_f32);
        let bin_node = ConditionalSelectGen_usize_f32::bin_node(this as *const ConditionalSelectGen_usize_f32);
        let mut bin_node_use: *mut Node = std::ptr::null_mut::<Node>();
        let select = ConditionalSelectGen_usize_f32::select(this as *const ConditionalSelectGen_usize_f32);
        let mut add_op = std::ptr::null::<Operator>();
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
}

impl UInt64ConditionalSelectGen_u32 {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> *mut Node {
        let m: *mut BufferedRawMachineAssemblerTester_u32 =
            ConditionalSelectGen_usize_u32::m(this as *mut ConditionalSelectGen_usize_u32);
        let bin_node = ConditionalSelectGen_usize_u32::bin_node(this as *const ConditionalSelectGen_usize_u32);
        let mut bin_node_use: *mut Node = std::ptr::null_mut::<Node>();
        let select = ConditionalSelectGen_usize_u32::select(this as *const ConditionalSelectGen_usize_u32);
        let mut add_op = std::ptr::null::<Operator>();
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
}

impl UInt64ConditionalSelectGen_usize {
    #[inline]
    pub unsafe fn AddBinopUse(this: *mut Self) -> *mut Node {
        let m: *mut BufferedRawMachineAssemblerTester_usize =
            ConditionalSelectGen_usize_usize::m(this as *mut ConditionalSelectGen_usize_usize);
        let bin_node = ConditionalSelectGen_usize_usize::bin_node(this as *const ConditionalSelectGen_usize_usize);
        let mut bin_node_use: *mut Node = std::ptr::null_mut::<Node>();
        let select = ConditionalSelectGen_usize_usize::select(this as *const ConditionalSelectGen_usize_usize);
        let mut add_op = std::ptr::null::<Operator>();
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
    pub base: TestWithIsolateAndZone,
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Word32SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(features, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            features,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_u32);
                    BufferedRawMachineAssemblerTester_u32::ctor_MachineType_7130(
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
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester_u32::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_u32::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_u32::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_u32::Parameter(m, 3);
                    ConditionalSelectGen_u32_u32::BuildGraph(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::Word32Select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_RawMachineAssembler,
                        ))
                        .op(),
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
}

pub static SelectCombineTest_Word32SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Word32SelectCombineInt32CompareZero_Test_test_info_() {
    *SelectCombineTest_Word32SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f0e);
        string::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                239,
            ),
            unique_ptr_8f0e::release({
                *t_4.p() = make_unique_f4ee();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Word32SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Word64SelectCombineInt32CompareZero_Test {
    pub base: TestWithIsolateAndZone,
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Word64SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(features, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            features,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_usize);
                    BufferedRawMachineAssemblerTester_usize::ctor_MachineType_e5a9(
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
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester_usize::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_usize::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_usize::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_usize::Parameter(m, 3);
                    ConditionalSelectGen_u32_usize::BuildGraph(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::Word64Select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_RawMachineAssembler,
                        ))
                        .op(),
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
}

pub static SelectCombineTest_Word64SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Word64SelectCombineInt32CompareZero_Test_test_info_() {
    *SelectCombineTest_Word64SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f1b);
        string::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                271,
            ),
            unique_ptr_0f1b::release({
                *t_4.p() = make_unique_e3e3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Word64SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Float32SelectCombineInt32CompareZero_Test {
    pub base: TestWithIsolateAndZone,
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Float32SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(features, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType(
            features,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_f32);
                    BufferedRawMachineAssemblerTester_f32::ctor_MachineType_223c(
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
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester_f32::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_f32::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_f32::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_f32::Parameter(m, 3);
                    ConditionalSelectGen_u32_f32::BuildGraph(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::Float32Select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_RawMachineAssembler,
                        ))
                        .op(),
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
}

pub static SelectCombineTest_Float32SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Float32SelectCombineInt32CompareZero_Test_test_info_() {
    *SelectCombineTest_Float32SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1115);
        string::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    305,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                305,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                305,
            ),
            unique_ptr_1115::release({
                *t_4.p() = make_unique_3e6a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Float32SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Float64SelectCombineInt32CompareZero_Test {
    pub base: TestWithIsolateAndZone,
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Float64SelectCombineInt32CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(features, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType(
            features,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_f64);
                    BufferedRawMachineAssemblerTester_f64::ctor_MachineType_ed22(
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
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester_f64::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_f64::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_f64::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_f64::Parameter(m, 3);
                    ConditionalSelectGen_u32_f64::BuildGraph(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::Float64Select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_RawMachineAssembler,
                        ))
                        .op(),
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
}

pub static SelectCombineTest_Float64SelectCombineInt32CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Float64SelectCombineInt32CompareZero_Test_test_info_() {
    *SelectCombineTest_Float64SelectCombineInt32CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e28c);
        string::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    337,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                337,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                337,
            ),
            unique_ptr_e28c::release({
                *t_4.p() = make_unique_d90e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Float64SelectCombineInt32CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Word32SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(features, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            features,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_u32);
                    BufferedRawMachineAssemblerTester_u32::ctor_MachineType_7130(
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
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester_u32::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_u32::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_u32::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_u32::Parameter(m, 3);
                    ConditionalSelectGen_usize_u32::BuildGraph(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::Word32Select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_RawMachineAssembler,
                        ))
                        .op(),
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
}

pub static SelectCombineTest_Word32SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Word32SelectCombineInt64CompareZero_Test_test_info_() {
    *SelectCombineTest_Word32SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eb01);
        string::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    378,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                378,
            ),
            unique_ptr_eb01::release({
                *t_4.p() = make_unique_c31b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Word32SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Word64SelectCombineInt64CompareZero_Test {
    pub base: TestWithIsolateAndZone,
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Word64SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(features, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType(
            features,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_usize);
                    BufferedRawMachineAssemblerTester_usize::ctor_MachineType_e5a9(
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
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester_usize::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_usize::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_usize::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_usize::Parameter(m, 3);
                    ConditionalSelectGen_usize_usize::BuildGraph(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::Word64Select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_RawMachineAssembler,
                        ))
                        .op(),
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
}

pub static SelectCombineTest_Word64SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Word64SelectCombineInt64CompareZero_Test_test_info_() {
    *SelectCombineTest_Word64SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e6b1_4e6b1);
        string::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    410,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                410,
            ),
            __Cr_unique_ptr_e6b1_4e6b1::release({
                *t_4.p() = make_unique_6ead();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Word64SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Float32SelectCombineInt64CompareZero_Test {
    pub base: TestWithIsolateAndZone,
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Float32SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(features, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType(
            features,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_f32);
                    BufferedRawMachineAssemblerTester_f32::ctor_MachineType_223c(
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
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester_f32::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_f32::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_f32::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_f32::Parameter(m, 3);
                    ConditionalSelectGen_usize_f32::BuildGraph(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::Float32Select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_RawMachineAssembler,
                        ))
                        .op(),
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
}

pub static SelectCombineTest_Float32SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Float32SelectCombineInt64CompareZero_Test_test_info_() {
    *SelectCombineTest_Float32SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e570);
        string::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    444,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                444,
            ),
            unique_ptr_e570::release({
                *t_4.p() = make_unique_e323();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Float32SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTest_Float64SelectCombineInt64CompareZero_Test {
    pub base: TestWithIsolateAndZone,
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
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const SelectCombineTest_Float64SelectCombineInt64CompareZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(features, RawMachineAssemblerTester_u32);
        RawMachineAssemblerTester_u32::ctor_MachineType(
            features,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    rt::large!(m, BufferedRawMachineAssemblerTester_f64);
                    BufferedRawMachineAssemblerTester_f64::ctor_MachineType_ed22(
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
                    let _gen = rt::guard(&raw mut gen_);
                    let lhs = BufferedRawMachineAssemblerTester_f64::Parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester_f64::Parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester_f64::Parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester_f64::Parameter(m, 3);
                    ConditionalSelectGen_usize_f64::BuildGraph(
                        &raw mut gen_.base,
                        MachineOperatorBuilder::Float64Select(RawMachineAssembler::machine(
                            &raw mut (*m).base.base_RawMachineAssembler,
                        ))
                        .op(),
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
}

pub static SelectCombineTest_Float64SelectCombineInt64CompareZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SelectCombineTest_Float64SelectCombineInt64CompareZero_Test_test_info_() {
    *SelectCombineTest_Float64SelectCombineInt64CompareZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e0ac);
        string::ctor_0(t_1.p(), c"SelectCombineTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    476,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                476,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/select-combine-unittest.cc".as_ptr(),
                476,
            ),
            unique_ptr_e0ac::release({
                *t_4.p() = make_unique_5c3f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SelectCombineTest_Float64SelectCombineInt64CompareZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}
