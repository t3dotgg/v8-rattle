// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/branch-combine-unittest.cc

use crate::lib::memory::{
    UniquePtrBranchCombineTestBranchCombineEffectLevelTest, UniquePtrBranchCombineTestBranchCombineFloat64ComparesTest,
    UniquePtrBranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest,
    UniquePtrBranchCombineTestBranchCombineInt32AddLessThanZeroTest,
    UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest,
    UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest,
    UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest,
    UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest,
    UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest,
    UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest,
    UniquePtrBranchCombineTestBranchCombineInt32CmpITest, UniquePtrBranchCombineTestBranchCombineInt32CmpPTest,
    UniquePtrBranchCombineTestBranchCombineInt32GreaterThanZero1Test,
    UniquePtrBranchCombineTestBranchCombineInt32LessThanZero1Test,
    UniquePtrBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest,
    UniquePtrBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest,
    UniquePtrBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest,
    UniquePtrBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest,
    UniquePtrBranchCombineTestBranchCombineUint32AddGreaterThanZeroTest,
    UniquePtrBranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest,
    UniquePtrBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest,
    UniquePtrBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest,
    UniquePtrBranchCombineTestBranchCombineUint32LessThan100_1Test,
    UniquePtrBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test,
    UniquePtrBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest,
    UniquePtrBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest,
    UniquePtrBranchCombineTestBranchCombineUint32ZeroLessThanAddTest,
    UniquePtrBranchCombineTestBranchCombineUint32ZeroLessThanAndTest,
    UniquePtrBranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest,
    UniquePtrBranchCombineTestBranchCombineWord32AndLessThanZeroTest,
    UniquePtrBranchCombineTestBranchCombineWord32EqualITest, UniquePtrBranchCombineTestBranchCombineWord32EqualPTest,
    UniquePtrBranchCombineTestBranchCombineWord32EqualZero1Test,
    UniquePtrBranchCombineTestBranchCombineWord32EqualZeroChainTest,
    UniquePtrBranchCombineTestBranchCombineZeroLessThanInt32_1Test, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::check_eq;
use crate::src::base::macros::arraysize;
use crate::src::base::overflowing_math::add_with_wraparound;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::raw_machine_assembler::{RawMachineAssembler, RawMachineLabel, RawMachineLabelType};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::codegen_tester::{
    BinopGen, CompareWrapper, Int32BinopInputShapeTester, RawMachineAssemblerTesterVtable,
};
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

pub static INT32CMP_OPCODES: rt::Global<[IrOpcodeValue; 5]> = rt::Global::new([
    IrOpcodeValue::Word32Equal,
    IrOpcodeValue::Int32LessThan,
    IrOpcodeValue::Int32LessThanOrEqual,
    IrOpcodeValue::Uint32LessThan,
    IrOpcodeValue::Uint32LessThanOrEqual,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineWord32EqualZero1Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineWord32EqualZero1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x == 0
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32()));
        let eq_constant: i32 = -1033;
        let ne_constant: i32 = 825118;
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::word32_equal(
                &raw mut (*m).base_raw_machine_assembler,
                p0,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            ),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, eq_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ne_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if a == 0 { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineWord32EqualZero1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineWord32EqualZero_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                23,
            ),
            UniquePtrBranchCombineTestBranchCombineWord32EqualZero1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineWord32EqualZero1Test>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineWord32EqualZero1Test>::new_branch_combine_test_branch_combine_word32_equal_zero_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineWord32EqualZero1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineWord32EqualZero1TestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualZero1Test),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualZero1Test),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualZero1Test),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualZero1Test),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualZero1Test),
    pub setup: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualZero1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO1_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineWord32EqualZero1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineWord32EqualZero1TestVtable {
        destroy: BranchCombineTestBranchCombineWord32EqualZero1Test::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineWord32EqualZero1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineWord32EqualZero1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineWord32EqualZeroChainTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineWord32EqualZeroChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with a chain of x == 0 == 0 == 0 ...
        let eq_constant: i32 = -1133;
        let ne_constant: i32 = 815118;
        for k in 0..6i32 {
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32()));
            let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
            rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
            rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
            let mut cond = p0;
            for _ in 0..k {
                cond = RawMachineAssembler::word32_equal(
                    &raw mut (*m).base_raw_machine_assembler,
                    cond,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
                );
            }
            RawMachineAssembler::branch(
                &raw mut (*m).base_raw_machine_assembler,
                cond,
                &raw mut blocka,
                &raw mut blockb,
                BranchHint::None,
            );
            RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, eq_constant),
            );
            RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ne_constant),
            );
            let range = ValueHelper::int32_vector();
            for a in rt::values(range.begin(), range.end()) {
                let expect: i32 = if (k & 1) == 1 {
                    if a == 0 { eq_constant } else { ne_constant }
                } else if a == 0 {
                    ne_constant
                } else {
                    eq_constant
                };
                check_eq!(expect, CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO_CHAIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_word32_equal_zero_chain_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO_CHAIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineWord32EqualZeroChainTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineWord32EqualZero_chain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrBranchCombineTestBranchCombineWord32EqualZeroChainTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineWord32EqualZeroChainTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineWord32EqualZeroChainTest>::new_branch_combine_test_branch_combine_word32_equal_zero_chain_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineWord32EqualZeroChainTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO_CHAIN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineWord32EqualZeroChainTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualZeroChainTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualZeroChainTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualZeroChainTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualZeroChainTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualZeroChainTest),
    pub setup:
        unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualZeroChainTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineWord32EqualZeroChainTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineWord32EqualZeroChainTestVtable {
        destroy: BranchCombineTestBranchCombineWord32EqualZeroChainTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineWord32EqualZeroChainTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineWord32EqualZeroChainTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32LessThanZero1Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32LessThanZero1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x < 0
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32()));
        let eq_constant: i32 = -1433;
        let ne_constant: i32 = 845118;
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_less_than(
                &raw mut (*m).base_raw_machine_assembler,
                p0,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            ),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, eq_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ne_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if a < 0 { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_LESS_THAN_ZERO_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_less_than_zero_1_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_LESS_THAN_ZERO_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32LessThanZero1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32LessThanZero_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                72,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32LessThanZero1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineInt32LessThanZero1Test>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineInt32LessThanZero1Test>::new_branch_combine_test_branch_combine_int32_less_than_zero_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32LessThanZero1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_LESS_THAN_ZERO1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32LessThanZero1TestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32LessThanZero1Test),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32LessThanZero1Test),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32LessThanZero1Test),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32LessThanZero1Test),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32LessThanZero1Test),
    pub setup:
        unsafe fn(*mut BranchCombineTestBranchCombineInt32LessThanZero1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_LESS_THAN_ZERO1_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32LessThanZero1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32LessThanZero1TestVtable {
        destroy: BranchCombineTestBranchCombineInt32LessThanZero1Test::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32LessThanZero1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32LessThanZero1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32LessThan100_1Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineUint32LessThan100_1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x < 100
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Uint32()));
        let eq_constant: i32 = 1471;
        let ne_constant: i32 = 88845718;
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::uint32_less_than(
                &raw mut (*m).base_raw_machine_assembler,
                p0,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 100),
            ),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, eq_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ne_constant),
        );
        let range = ValueHelper::uint32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if a < 100 { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_u32(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN100_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_uint32_less_than100_1_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN100_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineUint32LessThan100_1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineUint32LessThan100_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                93,
            ),
            UniquePtrBranchCombineTestBranchCombineUint32LessThan100_1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineUint32LessThan100_1Test>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineUint32LessThan100_1Test>::new_branch_combine_test_branch_combine_uint32_less_than100_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineUint32LessThan100_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN100_1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32LessThan100_1TestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineUint32LessThan100_1Test),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineUint32LessThan100_1Test),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineUint32LessThan100_1Test),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineUint32LessThan100_1Test),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineUint32LessThan100_1Test),
    pub setup:
        unsafe fn(*mut BranchCombineTestBranchCombineUint32LessThan100_1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN100_1_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineUint32LessThan100_1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineUint32LessThan100_1TestVtable {
        destroy: BranchCombineTestBranchCombineUint32LessThan100_1Test::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineUint32LessThan100_1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineUint32LessThan100_1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x <= 100
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Uint32()));
        let eq_constant: i32 = 1479;
        let ne_constant: i32 = 77845719;
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::uint32_less_than_or_equal(
                &raw mut (*m).base_raw_machine_assembler,
                p0,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 100),
            ),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, eq_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ne_constant),
        );
        let range = ValueHelper::uint32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if a <= 100 { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_u32(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN_OR_EQUAL100_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_uint32_less_than_or_equal100_1_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN_OR_EQUAL100_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineUint32LessThanOrEqual100_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                114,
            ),
            UniquePtrBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test>::new_branch_combine_test_branch_combine_uint32_less_than_or_equal100_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN_OR_EQUAL100_1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32LessThanOrEqual100_1TestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN_OR_EQUAL100_1_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineUint32LessThanOrEqual100_1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineUint32LessThanOrEqual100_1TestVtable {
        destroy: BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineZeroLessThanInt32_1Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineZeroLessThanInt32_1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with 0 < x
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32()));
        let eq_constant: i32 = -2033;
        let ne_constant: i32 = 225118;
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_less_than(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
                p0,
            ),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, eq_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ne_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if 0 < a { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_ZERO_LESS_THAN_INT32_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_zero_less_than_int32_1_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_ZERO_LESS_THAN_INT32_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineZeroLessThanInt32_1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineZeroLessThanInt32_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrBranchCombineTestBranchCombineZeroLessThanInt32_1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineZeroLessThanInt32_1Test>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineZeroLessThanInt32_1Test>::new_branch_combine_test_branch_combine_zero_less_than_int32_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineZeroLessThanInt32_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_ZERO_LESS_THAN_INT32_1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineZeroLessThanInt32_1TestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineZeroLessThanInt32_1Test),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineZeroLessThanInt32_1Test),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineZeroLessThanInt32_1Test),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineZeroLessThanInt32_1Test),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineZeroLessThanInt32_1Test),
    pub setup:
        unsafe fn(*mut BranchCombineTestBranchCombineZeroLessThanInt32_1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_ZERO_LESS_THAN_INT32_1_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineZeroLessThanInt32_1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineZeroLessThanInt32_1TestVtable {
        destroy: BranchCombineTestBranchCombineZeroLessThanInt32_1Test::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineZeroLessThanInt32_1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineZeroLessThanInt32_1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32GreaterThanZero1Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32GreaterThanZero1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x > 0
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32()));
        let eq_constant: i32 = -1073;
        let ne_constant: i32 = 825178;
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_greater_than(
                &raw mut (*m).base_raw_machine_assembler,
                p0,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            ),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, eq_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ne_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if a > 0 { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_GREATER_THAN_ZERO_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_greater_than_zero_1_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_GREATER_THAN_ZERO_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32GreaterThanZero1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32GreaterThanZero_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                156,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32GreaterThanZero1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineInt32GreaterThanZero1Test>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineInt32GreaterThanZero1Test>::new_branch_combine_test_branch_combine_int32_greater_than_zero_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32GreaterThanZero1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_GREATER_THAN_ZERO1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32GreaterThanZero1TestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32GreaterThanZero1Test),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32GreaterThanZero1Test),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32GreaterThanZero1Test),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32GreaterThanZero1Test),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32GreaterThanZero1Test),
    pub setup:
        unsafe fn(*mut BranchCombineTestBranchCombineInt32GreaterThanZero1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_GREATER_THAN_ZERO1_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32GreaterThanZero1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32GreaterThanZero1TestVtable {
        destroy: BranchCombineTestBranchCombineInt32GreaterThanZero1Test::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32GreaterThanZero1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32GreaterThanZero1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineWord32EqualPTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineWord32EqualPTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with an Word32Equal.
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32(), MachineType::Int32()));
        let eq_constant: i32 = -1035;
        let ne_constant: i32 = 825018;
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::word32_equal(&raw mut (*m).base_raw_machine_assembler, p0, p1),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, eq_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ne_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if a == b { eq_constant } else { ne_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_P_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_word32_equal_p_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_P_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineWord32EqualPTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineWord32EqualP".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                177,
            ),
            UniquePtrBranchCombineTestBranchCombineWord32EqualPTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineWord32EqualPTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineWord32EqualPTest>::new_branch_combine_test_branch_combine_word32_equal_p_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineWord32EqualPTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_P_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineWord32EqualPTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualPTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualPTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualPTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualPTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualPTest),
    pub setup: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualPTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_P_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineWord32EqualPTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineWord32EqualPTestVtable {
        destroy: BranchCombineTestBranchCombineWord32EqualPTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineWord32EqualPTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineWord32EqualPTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineWord32EqualITest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineWord32EqualITest {
    pub unsafe fn test_body(this: *mut Self) {
        let eq_constant: i32 = -1135;
        let ne_constant: i32 = 925718;
        for left in 0..2i32 {
            let range = ValueHelper::int32_vector();
            for a in rt::values(range.begin(), range.end()) {
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                            MachineType::Int32()
                        )
                );
                let p0 = RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, a);
                let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
                rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
                rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
                if left == 1 {
                    RawMachineAssembler::branch(
                        &raw mut (*m).base_raw_machine_assembler,
                        RawMachineAssembler::word32_equal(&raw mut (*m).base_raw_machine_assembler, p0, p1),
                        &raw mut blocka,
                        &raw mut blockb,
                        BranchHint::None,
                    );
                }
                if left == 0 {
                    RawMachineAssembler::branch(
                        &raw mut (*m).base_raw_machine_assembler,
                        RawMachineAssembler::word32_equal(&raw mut (*m).base_raw_machine_assembler, p1, p0),
                        &raw mut blocka,
                        &raw mut blockb,
                        BranchHint::None,
                    );
                }
                RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, eq_constant),
                );
                RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ne_constant),
                );
                let range_2 = ValueHelper::int32_vector();
                for b in rt::values(range_2.begin(), range_2.end()) {
                    let expect: i32 = if a == b { eq_constant } else { ne_constant };
                    check_eq!(expect, CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, b), c"expect == m.Call(b)");
                }
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_I_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_word32_equal_i_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_I_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineWord32EqualITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineWord32EqualI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                201,
            ),
            UniquePtrBranchCombineTestBranchCombineWord32EqualITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineWord32EqualITest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineWord32EqualITest>::new_branch_combine_test_branch_combine_word32_equal_i_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineWord32EqualITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_I_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineWord32EqualITestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualITest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualITest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualITest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualITest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualITest),
    pub setup: unsafe fn(*mut BranchCombineTestBranchCombineWord32EqualITest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_I_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineWord32EqualITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineWord32EqualITestVtable {
        destroy: BranchCombineTestBranchCombineWord32EqualITest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineWord32EqualITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineWord32EqualITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpPTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32CmpPTest {
    pub unsafe fn test_body(this: *mut Self) {
        let eq_constant: i32 = -1235;
        let ne_constant: i32 = 725018;
        for op in 0..2i32 {
            rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32(), MachineType::Int32()));
            let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
            let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
            rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
            rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
            if op == 0 {
                RawMachineAssembler::branch(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_less_than(&raw mut (*m).base_raw_machine_assembler, p0, p1),
                    &raw mut blocka,
                    &raw mut blockb,
                    BranchHint::None,
                );
            }
            if op == 1 {
                RawMachineAssembler::branch(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_less_than_or_equal(&raw mut (*m).base_raw_machine_assembler, p0, p1),
                    &raw mut blocka,
                    &raw mut blockb,
                    BranchHint::None,
                );
            }
            RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, eq_constant),
            );
            RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ne_constant),
            );
            let range = ValueHelper::int32_vector();
            for a in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::int32_vector();
                for b in rt::values(range_2.begin(), range_2.end()) {
                    let mut expect: i32 = 0;
                    if op == 0 {
                        expect = if a < b { eq_constant } else { ne_constant };
                    }
                    if op == 1 {
                        expect = if a <= b { eq_constant } else { ne_constant };
                    }
                    check_eq!(
                        expect,
                        CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, a, b),
                        c"expect == m.Call(a, b)"
                    );
                }
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_P_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_cmp_p_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_P_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32CmpPTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32CmpP".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                229,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32CmpPTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineInt32CmpPTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineInt32CmpPTest>::new_branch_combine_test_branch_combine_int32_cmp_p_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32CmpPTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_P_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpPTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpPTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpPTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpPTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpPTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpPTest),
    pub setup: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpPTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_P_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32CmpPTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32CmpPTestVtable {
        destroy: BranchCombineTestBranchCombineInt32CmpPTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32CmpPTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32CmpPTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpITest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32CmpITest {
    pub unsafe fn test_body(this: *mut Self) {
        let eq_constant: i32 = -1175;
        let ne_constant: i32 = 927711;
        for op in 0..2i32 {
            let range = ValueHelper::int32_vector();
            for a in rt::values(range.begin(), range.end()) {
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                            MachineType::Int32()
                        )
                );
                let p0 = RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, a);
                let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
                rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
                rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
                if op == 0 {
                    RawMachineAssembler::branch(
                        &raw mut (*m).base_raw_machine_assembler,
                        RawMachineAssembler::int32_less_than(&raw mut (*m).base_raw_machine_assembler, p0, p1),
                        &raw mut blocka,
                        &raw mut blockb,
                        BranchHint::None,
                    );
                }
                if op == 1 {
                    RawMachineAssembler::branch(
                        &raw mut (*m).base_raw_machine_assembler,
                        RawMachineAssembler::int32_less_than_or_equal(&raw mut (*m).base_raw_machine_assembler, p0, p1),
                        &raw mut blocka,
                        &raw mut blockb,
                        BranchHint::None,
                    );
                }
                RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, eq_constant),
                );
                RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ne_constant),
                );
                let range_2 = ValueHelper::int32_vector();
                for b in rt::values(range_2.begin(), range_2.end()) {
                    let mut expect: i32 = 0;
                    if op == 0 {
                        expect = if a < b { eq_constant } else { ne_constant };
                    }
                    if op == 1 {
                        expect = if a <= b { eq_constant } else { ne_constant };
                    }
                    check_eq!(expect, CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, b), c"expect == m.Call(b)");
                }
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_I_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_cmp_i_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_I_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32CmpITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32CmpI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                258,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32CmpITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineInt32CmpITest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineInt32CmpITest>::new_branch_combine_test_branch_combine_int32_cmp_i_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32CmpITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_I_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpITestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpITest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpITest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpITest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpITest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpITest),
    pub setup: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpITest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_I_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32CmpITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32CmpITestVtable {
        destroy: BranchCombineTestBranchCombineInt32CmpITest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32CmpITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32CmpITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Now come the sophisticated tests for many input shape combinations.

/// Materializes a boolean (1 or 0) from a comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CmpMaterializeBoolGen {
    pub base: BinopGen,
    pub w: CompareWrapper,
    pub invert: bool,
}

impl CmpMaterializeBoolGen {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BinopGen::destroy(this as *mut BinopGen); }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, i: bool) -> Self {
        let mut this = Self { base: BinopGen::new(), w: CompareWrapper::new(opcode), invert: i };
        this.base.vptr = &raw const CMP_MATERIALIZE_BOOL_GEN_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn gen_(this: *mut Self, m: *mut RawMachineAssemblerTesterVtable<i32>, a: *mut Node, b: *mut Node) {
        let mut cond = (*this).w.make_node(m, a, b);
        if (*this).invert {
            cond = RawMachineAssembler::word32_equal(
                &raw mut (*m).base_raw_machine_assembler,
                cond,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            );
        }
        RawMachineAssembler::return_(&raw mut (*m).base_raw_machine_assembler, cond);
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, a: i32, b: i32) -> i32 {
        if (*this).invert {
            return if !(*this).w.int32_compare(a, b) { 1 } else { 0 };
        }
        if (*this).w.int32_compare(a, b) { 1 } else { 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CmpMaterializeBoolGenVtable {
    pub gen_: unsafe fn(*mut CmpMaterializeBoolGen, *mut RawMachineAssemblerTesterVtable<i32>, *mut Node, *mut Node),
    pub expected: unsafe fn(*mut CmpMaterializeBoolGen, i32, i32) -> i32,
    pub destroy: unsafe fn(*mut CmpMaterializeBoolGen),
    pub delete: unsafe fn(*mut CmpMaterializeBoolGen),
}

pub static CMP_MATERIALIZE_BOOL_GEN_VTABLE: rt::Const<(rt::VTable<CmpMaterializeBoolGenVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CmpMaterializeBoolGenVtable {
            gen_: CmpMaterializeBoolGen::gen_,
            expected: CmpMaterializeBoolGen::expected,
            destroy: CmpMaterializeBoolGen::destroy,
            delete: |p0| unsafe {
                CmpMaterializeBoolGen::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

/// Generates a branch and return one of two values from a comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CmpBranchGen {
    pub base: BinopGen,
    pub w: CompareWrapper,
    pub invert: bool,
    pub true_first: bool,
    pub eq_constant: i32,
    pub ne_constant: i32,
}

impl CmpBranchGen {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BinopGen::destroy(this as *mut BinopGen); }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, i: bool, t: bool, eq: i32, ne: i32) -> Self {
        let mut this = Self {
            base: BinopGen::new(),
            w: CompareWrapper::new(opcode),
            invert: i,
            true_first: t,
            eq_constant: eq,
            ne_constant: ne,
        };
        this.base.vptr = &raw const CMP_BRANCH_GEN_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn gen_(this: *mut Self, m: *mut RawMachineAssemblerTesterVtable<i32>, a: *mut Node, b: *mut Node) {
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        let mut cond = (*this).w.make_node(m, a, b);
        if (*this).invert {
            cond = RawMachineAssembler::word32_equal(
                &raw mut (*m).base_raw_machine_assembler,
                cond,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            );
        }
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            cond,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        if (*this).true_first {
            RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, (*this).eq_constant),
            );
            RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, (*this).ne_constant),
            );
        } else {
            RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, (*this).ne_constant),
            );
            RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
            RawMachineAssembler::return_(
                &raw mut (*m).base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, (*this).eq_constant),
            );
        }
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, a: i32, b: i32) -> i32 {
        if (*this).invert {
            return if !(*this).w.int32_compare(a, b) { (*this).eq_constant } else { (*this).ne_constant };
        }
        if (*this).w.int32_compare(a, b) { (*this).eq_constant } else { (*this).ne_constant }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CmpBranchGenVtable {
    pub gen_: unsafe fn(*mut CmpBranchGen, *mut RawMachineAssemblerTesterVtable<i32>, *mut Node, *mut Node),
    pub expected: unsafe fn(*mut CmpBranchGen, i32, i32) -> i32,
    pub destroy: unsafe fn(*mut CmpBranchGen),
    pub delete: unsafe fn(*mut CmpBranchGen),
}

pub static CMP_BRANCH_GEN_VTABLE: rt::Const<(rt::VTable<CmpBranchGenVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CmpBranchGenVtable {
        gen_: CmpBranchGen::gen_,
        expected: CmpBranchGen::expected,
        destroy: CmpBranchGen::destroy,
        delete: |p0| unsafe {
            CmpBranchGen::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) {
            let mut gen_ = CmpMaterializeBoolGen::new(*(INT32CMP_OPCODES.p() as *mut IrOpcodeValue).add(i), false);
            let mut tester = Int32BinopInputShapeTester::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), &raw mut gen_ as *mut BinopGen);
            Int32BinopInputShapeTester::test_all_input_shapes(&raw mut tester);
            i += 1;
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_MATERIALIZED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_materialized_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_MATERIALIZED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32CmpAllInputShapes_materialized".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    344,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                344,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                344,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest>::new_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_materialized_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_MATERIALIZED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_MATERIALIZED_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTestVtable {
        destroy: BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) {
            let mut gen_ = CmpMaterializeBoolGen::new(*(INT32CMP_OPCODES.p() as *mut IrOpcodeValue).add(i), true);
            let mut tester = Int32BinopInputShapeTester::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), &raw mut gen_ as *mut BinopGen);
            Int32BinopInputShapeTester::test_all_input_shapes(&raw mut tester);
            i += 1;
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERTED_MATERIALIZED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverted_materialized_test_test_info()
{
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERTED_MATERIALIZED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32CmpAllInputShapes_inverted_materialized".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    353,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                353,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest,
                        >::new_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverted_materialized_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERTED_MATERIALIZED_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERTED_MATERIALIZED_TEST_VTABLE: rt::Const<
    (rt::VTable<BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTestVtable {
        destroy: BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(INT32CMP_OPCODES.p() as *mut IrOpcodeValue).offset(i as isize),
                false,
                false,
                995 + i,
                -1011 - i,
            );
            let mut tester = Int32BinopInputShapeTester::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), &raw mut gen_ as *mut BinopGen);
            Int32BinopInputShapeTester::test_all_input_shapes(&raw mut tester);
            i += 1;
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_TRUE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_branch_true_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_TRUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32CmpAllInputShapes_branch_true".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    361,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                361,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest>::new_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_branch_true_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_TRUE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_TRUE_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTestVtable {
        destroy: BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(INT32CMP_OPCODES.p() as *mut IrOpcodeValue).offset(i as isize),
                false,
                true,
                795 + i,
                -2011 - i,
            );
            let mut tester = Int32BinopInputShapeTester::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), &raw mut gen_ as *mut BinopGen);
            Int32BinopInputShapeTester::test_all_input_shapes(&raw mut tester);
            i += 1;
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_FALSE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_branch_false_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_FALSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32CmpAllInputShapes_branch_false".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    369,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                369,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest>::new_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_branch_false_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_FALSE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_FALSE_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTestVtable {
        destroy: BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(INT32CMP_OPCODES.p() as *mut IrOpcodeValue).offset(i as isize),
                true,
                false,
                695 + i,
                -3011 - i,
            );
            let mut tester = Int32BinopInputShapeTester::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), &raw mut gen_ as *mut BinopGen);
            Int32BinopInputShapeTester::test_all_input_shapes(&raw mut tester);
            i += 1;
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_TRUE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverse_branch_true_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_TRUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32CmpAllInputShapes_inverse_branch_true".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    378,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                378,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest,
                        >::new_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverse_branch_true_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_TRUE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_TRUE_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTestVtable {
        destroy: BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(INT32CMP_OPCODES.p() as *mut IrOpcodeValue).offset(i as isize),
                true,
                true,
                595 + i,
                -4011 - i,
            );
            let mut tester = Int32BinopInputShapeTester::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), &raw mut gen_ as *mut BinopGen);
            Int32BinopInputShapeTester::test_all_input_shapes(&raw mut tester);
            i += 1;
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_FALSE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverse_branch_false_test_test_info()
{
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_FALSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32CmpAllInputShapes_inverse_branch_false".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    387,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                387,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest,
                        >::new_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverse_branch_false_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_FALSE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_FALSE_TEST_VTABLE: rt::Const<
    (rt::VTable<BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTestVtable {
        destroy: BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineFloat64ComparesTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineFloat64ComparesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inf: f64 = f64::INFINITY;
        let nan: f64 = f64::NAN;
        let mut inputs: [f64; 6] = [0.0, 1.0, -1.0, -inf, inf, nan];
        let eq_constant: i32 = -1733;
        let ne_constant: i32 = 915118;
        let mut input_a: f64 = 0.0;
        let mut input_b: f64 = 0.0;
        let mut cmps: [CompareWrapper; 3] = [
            CompareWrapper::new(IrOpcodeValue::Float64Equal),
            CompareWrapper::new(IrOpcodeValue::Float64LessThan),
            CompareWrapper::new(IrOpcodeValue::Float64LessThanOrEqual),
        ];
        let mut c: usize = 0;
        while c < arraysize!(cmps) {
            let cmp = *(&raw mut cmps as *mut CompareWrapper).add(c);
            for invert in 0..2i32 {
                rt::object!(
                    m =
                        RawMachineAssemblerTesterVtable::<i32>::construct_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let a = RawMachineAssembler::load_from_pointer(
                    &raw mut (*m).base_raw_machine_assembler,
                    &raw mut input_a as *mut rt::c_void,
                    MachineType::Float64(),
                    0,
                );
                let b = RawMachineAssembler::load_from_pointer(
                    &raw mut (*m).base_raw_machine_assembler,
                    &raw mut input_b as *mut rt::c_void,
                    MachineType::Float64(),
                    0,
                );
                rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
                rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
                let mut cond = cmp.make_node(m, a, b);
                if invert != 0 {
                    cond = RawMachineAssembler::word32_equal(
                        &raw mut (*m).base_raw_machine_assembler,
                        cond,
                        RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
                    );
                }
                RawMachineAssembler::branch(
                    &raw mut (*m).base_raw_machine_assembler,
                    cond,
                    &raw mut blocka,
                    &raw mut blockb,
                    BranchHint::None,
                );
                RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, eq_constant),
                );
                RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
                RawMachineAssembler::return_(
                    &raw mut (*m).base_raw_machine_assembler,
                    RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, ne_constant),
                );
                let mut i: usize = 0;
                while i < arraysize!(inputs) {
                    let mut j: usize = 0;
                    while j < arraysize!(inputs) {
                        input_a = *(&raw mut inputs as *mut f64).add(i);
                        input_b = *(&raw mut inputs as *mut f64).add(j);
                        let expected: i32 = if invert != 0 {
                            if cmp.float64_compare(input_a, input_b) { ne_constant } else { eq_constant }
                        } else if cmp.float64_compare(input_a, input_b) {
                            eq_constant
                        } else {
                            ne_constant
                        };
                        check_eq!(
                            expected,
                            CallHelper::<i32>::call(m as *mut CallHelper<i32>),
                            c"expected == m.Call()"
                        );
                        j += 1;
                    }
                    i += 1;
                }
            }
            c += 1;
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_FLOAT64_COMPARES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_float64_compares_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_FLOAT64_COMPARES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineFloat64ComparesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineFloat64Compares".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    395,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                395,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                395,
            ),
            UniquePtrBranchCombineTestBranchCombineFloat64ComparesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineFloat64ComparesTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineFloat64ComparesTest>::new_branch_combine_test_branch_combine_float64_compares_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineFloat64ComparesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_FLOAT64_COMPARES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineFloat64ComparesTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineFloat64ComparesTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineFloat64ComparesTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineFloat64ComparesTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineFloat64ComparesTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineFloat64ComparesTest),
    pub setup: unsafe fn(*mut BranchCombineTestBranchCombineFloat64ComparesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_FLOAT64_COMPARES_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineFloat64ComparesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineFloat64ComparesTestVtable {
        destroy: BranchCombineTestBranchCombineFloat64ComparesTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineFloat64ComparesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineFloat64ComparesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineEffectLevelTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineEffectLevelTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that the load doesn't get folded into the branch, as there's a store
        // between them. See http://crbug.com/611976.
        let mut input: i32 = 0;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let a = RawMachineAssembler::load_from_pointer(
            &raw mut (*m).base_raw_machine_assembler,
            &raw mut input as *mut rt::c_void,
            MachineType::Int32(),
            0,
        );
        let compare = RawMachineAssembler::word32_and(
            &raw mut (*m).base_raw_machine_assembler,
            a,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 1),
        );
        let equal = RawMachineAssembler::word32_equal(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
        );
        RawMachineAssembler::store_to_pointer(
            &raw mut (*m).base_raw_machine_assembler,
            &raw mut input as *mut rt::c_void,
            MachineRepresentation::Word32,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 1),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            equal,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 42),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
        );
        check_eq!(42, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"42 == m.Call()");
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_EFFECT_LEVEL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_effect_level_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_EFFECT_LEVEL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineEffectLevelTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineEffectLevel".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    442,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                442,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                442,
            ),
            UniquePtrBranchCombineTestBranchCombineEffectLevelTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineEffectLevelTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineEffectLevelTest>::new_branch_combine_test_branch_combine_effect_level_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineEffectLevelTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_EFFECT_LEVEL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineEffectLevelTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineEffectLevelTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineEffectLevelTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineEffectLevelTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineEffectLevelTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineEffectLevelTest),
    pub setup: unsafe fn(*mut BranchCombineTestBranchCombineEffectLevelTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_EFFECT_LEVEL_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineEffectLevelTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineEffectLevelTestVtable {
        destroy: BranchCombineTestBranchCombineEffectLevelTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineEffectLevelTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineEffectLevelTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32AddLessThanZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32AddLessThanZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32(), MachineType::Int32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::int32_add(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::int32_less_than(
            &raw mut (*m).base_raw_machine_assembler,
            add,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if add_with_wraparound(a, b) < 0 { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ADD_LESS_THAN_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_add_less_than_zero_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ADD_LESS_THAN_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32AddLessThanZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32AddLessThanZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    463,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                463,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                463,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32AddLessThanZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineInt32AddLessThanZeroTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineInt32AddLessThanZeroTest>::new_branch_combine_test_branch_combine_int32_add_less_than_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32AddLessThanZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ADD_LESS_THAN_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32AddLessThanZeroTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32AddLessThanZeroTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32AddLessThanZeroTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32AddLessThanZeroTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32AddLessThanZeroTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32AddLessThanZeroTest),
    pub setup:
        unsafe fn(*mut BranchCombineTestBranchCombineInt32AddLessThanZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ADD_LESS_THAN_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32AddLessThanZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32AddLessThanZeroTestVtable {
        destroy: BranchCombineTestBranchCombineInt32AddLessThanZeroTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32AddLessThanZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32AddLessThanZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32(), MachineType::Int32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::int32_add(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::int32_greater_than_or_equal(
            &raw mut (*m).base_raw_machine_assembler,
            add,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if add_with_wraparound(a, b) >= 0 { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ADD_GREATER_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_add_greater_than_or_equal_zero_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ADD_GREATER_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32AddGreaterThanOrEqualZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                490,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest>::new_branch_combine_test_branch_combine_int32_add_greater_than_or_equal_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ADD_GREATER_THAN_OR_EQUAL_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ADD_GREATER_THAN_OR_EQUAL_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTestVtable {
        destroy: BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32(), MachineType::Int32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::int32_add(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::int32_greater_than(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 > add_with_wraparound(a, b) { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_zero_greater_than_add_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32ZeroGreaterThanAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    517,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                517,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                517,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest>,
                >(TestFactoryImplVtable::<
                    BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest,
                >::new_branch_combine_test_branch_combine_int32_zero_greater_than_add_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_ADD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest),
    pub setup:
        unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTestVtable {
        destroy: BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32(), MachineType::Int32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::int32_add(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::int32_less_than_or_equal(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 <= add_with_wraparound(a, b) { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_ADD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_zero_less_than_or_equal_add_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32ZeroLessThanOrEqualAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    544,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                544,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                544,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest>::new_branch_combine_test_branch_combine_int32_zero_less_than_or_equal_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_ADD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTestVtable {
        destroy: BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Uint32(), MachineType::Uint32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::int32_add(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::uint32_less_than_or_equal(
            &raw mut (*m).base_raw_machine_assembler,
            add,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::uint32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if a.wrapping_add(b) <= 0 { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<u32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ADD_LESS_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_uint32_add_less_than_or_equal_zero_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ADD_LESS_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineUint32AddLessThanOrEqualZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    571,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                571,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                571,
            ),
            UniquePtrBranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest>::new_branch_combine_test_branch_combine_uint32_add_less_than_or_equal_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ADD_LESS_THAN_OR_EQUAL_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ADD_LESS_THAN_OR_EQUAL_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTestVtable {
        destroy: BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Uint32(), MachineType::Uint32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::int32_add(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::uint32_greater_than(
            &raw mut (*m).base_raw_machine_assembler,
            add,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::uint32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if a.wrapping_add(b) > 0 { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<u32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ADD_GREATER_THAN_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_uint32_add_greater_than_zero_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ADD_GREATER_THAN_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineUint32AddGreaterThanZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineUint32AddGreaterThanZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    597,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                597,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                597,
            ),
            UniquePtrBranchCombineTestBranchCombineUint32AddGreaterThanZeroTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest>,
                >(TestFactoryImplVtable::<
                    BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest,
                >::new_branch_combine_test_branch_combine_uint32_add_greater_than_zero_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ADD_GREATER_THAN_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32AddGreaterThanZeroTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ADD_GREATER_THAN_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineUint32AddGreaterThanZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineUint32AddGreaterThanZeroTestVtable {
        destroy: BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Uint32(), MachineType::Uint32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::int32_add(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::uint32_greater_than_or_equal(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::uint32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 >= a.wrapping_add(b) { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<u32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_ADD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_uint32_zero_greater_than_or_equal_add_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineUint32ZeroGreaterThanOrEqualAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    623,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                623,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                623,
            ),
            UniquePtrBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest>::new_branch_combine_test_branch_combine_uint32_zero_greater_than_or_equal_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_ADD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTestVtable {
        destroy: BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32ZeroLessThanAddTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineUint32ZeroLessThanAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Uint32(), MachineType::Uint32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::int32_add(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::uint32_less_than(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::uint32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 < a.wrapping_add(b) { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<u32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_uint32_zero_less_than_add_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineUint32ZeroLessThanAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineUint32ZeroLessThanAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    649,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                649,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                649,
            ),
            UniquePtrBranchCombineTestBranchCombineUint32ZeroLessThanAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineUint32ZeroLessThanAddTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineUint32ZeroLessThanAddTest>::new_branch_combine_test_branch_combine_uint32_zero_less_than_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineUint32ZeroLessThanAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_ADD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32ZeroLessThanAddTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroLessThanAddTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroLessThanAddTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroLessThanAddTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroLessThanAddTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroLessThanAddTest),
    pub setup:
        unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroLessThanAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineUint32ZeroLessThanAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineUint32ZeroLessThanAddTestVtable {
        destroy: BranchCombineTestBranchCombineUint32ZeroLessThanAddTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineUint32ZeroLessThanAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineUint32ZeroLessThanAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineWord32AndLessThanZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineWord32AndLessThanZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32(), MachineType::Int32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::word32_and(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::int32_less_than(
            &raw mut (*m).base_raw_machine_assembler,
            add,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if (a & b) < 0 { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_AND_LESS_THAN_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_word32_and_less_than_zero_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_AND_LESS_THAN_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineWord32AndLessThanZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineWord32AndLessThanZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    675,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                675,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                675,
            ),
            UniquePtrBranchCombineTestBranchCombineWord32AndLessThanZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineWord32AndLessThanZeroTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineWord32AndLessThanZeroTest>::new_branch_combine_test_branch_combine_word32_and_less_than_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineWord32AndLessThanZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_AND_LESS_THAN_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineWord32AndLessThanZeroTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineWord32AndLessThanZeroTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineWord32AndLessThanZeroTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineWord32AndLessThanZeroTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineWord32AndLessThanZeroTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineWord32AndLessThanZeroTest),
    pub setup:
        unsafe fn(*mut BranchCombineTestBranchCombineWord32AndLessThanZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_AND_LESS_THAN_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineWord32AndLessThanZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineWord32AndLessThanZeroTestVtable {
        destroy: BranchCombineTestBranchCombineWord32AndLessThanZeroTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineWord32AndLessThanZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineWord32AndLessThanZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32(), MachineType::Int32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::word32_and(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::int32_greater_than_or_equal(
            &raw mut (*m).base_raw_machine_assembler,
            add,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if (a & b) >= 0 { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_AND_GREATER_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_word32_and_greater_than_or_equal_zero_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_AND_GREATER_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineWord32AndGreaterThanOrEqualZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    701,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                701,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                701,
            ),
            UniquePtrBranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest>::new_branch_combine_test_branch_combine_word32_and_greater_than_or_equal_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_AND_GREATER_THAN_OR_EQUAL_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_AND_GREATER_THAN_OR_EQUAL_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTestVtable {
        destroy: BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32(), MachineType::Int32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::word32_and(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::int32_greater_than(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 > (a & b) { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_zero_greater_than_and_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32ZeroGreaterThanAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    727,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                727,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                727,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest>,
                >(TestFactoryImplVtable::<
                    BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest,
                >::new_branch_combine_test_branch_combine_int32_zero_greater_than_and_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_AND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest),
    pub setup:
        unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTestVtable {
        destroy: BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Int32(), MachineType::Int32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::word32_and(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::int32_less_than_or_equal(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 <= (a & b) { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_AND_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_zero_less_than_or_equal_and_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineInt32ZeroLessThanOrEqualAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    753,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                753,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                753,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest>::new_branch_combine_test_branch_combine_int32_zero_less_than_or_equal_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_AND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTestVtable {
        destroy: BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Uint32(), MachineType::Uint32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::word32_and(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::uint32_less_than_or_equal(
            &raw mut (*m).base_raw_machine_assembler,
            add,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::uint32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if (a & b) <= 0 { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<u32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_LESS_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_uint32_and_less_than_or_equal_zero_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_LESS_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineUint32AndLessThanOrEqualZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    779,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                779,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                779,
            ),
            UniquePtrBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest>::new_branch_combine_test_branch_combine_uint32_and_less_than_or_equal_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_LESS_THAN_OR_EQUAL_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_LESS_THAN_OR_EQUAL_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTestVtable {
        destroy: BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Uint32(), MachineType::Uint32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::word32_and(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::uint32_greater_than(
            &raw mut (*m).base_raw_machine_assembler,
            add,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::uint32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if (a & b) > 0 { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<u32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_GREATER_THAN_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_uint32_and_greater_than_zero_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_GREATER_THAN_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineUint32AndGreaterThanZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    805,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                805,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                805,
            ),
            UniquePtrBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest>,
                >(TestFactoryImplVtable::<
                    BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest,
                >::new_branch_combine_test_branch_combine_uint32_and_greater_than_zero_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_GREATER_THAN_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32AndGreaterThanZeroTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_GREATER_THAN_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineUint32AndGreaterThanZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineUint32AndGreaterThanZeroTestVtable {
        destroy: BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Uint32(), MachineType::Uint32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::word32_and(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::uint32_greater_than_or_equal(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::uint32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 >= (a & b) { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<u32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_AND_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_uint32_zero_greater_than_or_equal_and_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineUint32ZeroGreaterThanOrEqualAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    831,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                831,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                831,
            ),
            UniquePtrBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest>::new_branch_combine_test_branch_combine_uint32_zero_greater_than_or_equal_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_AND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest),
    pub setup: unsafe fn(
        *mut BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTestVtable {
        destroy: BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32ZeroLessThanAndTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BranchCombineTestBranchCombineUint32ZeroLessThanAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(m = RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_machine_type_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), MachineType::Uint32(), MachineType::Uint32()));
        let p0 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0);
        let p1 = RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1);
        let add = RawMachineAssembler::word32_and(&raw mut (*m).base_raw_machine_assembler, p0, p1);
        let compare = RawMachineAssembler::uint32_less_than(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base_raw_machine_assembler,
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, t_constant),
        );
        RawMachineAssembler::bind(&raw mut (*m).base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base_raw_machine_assembler, f_constant),
        );
        let range = ValueHelper::uint32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::uint32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 < (a & b) { t_constant } else { f_constant };
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<u32>(m as *mut CallHelper<i32>, a, b),
                    c"expect == m.Call(a, b)"
                );
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_uint32_zero_less_than_and_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchCombineTestBranchCombineUint32ZeroLessThanAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchCombineUint32ZeroLessThanAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    857,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                857,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                857,
            ),
            UniquePtrBranchCombineTestBranchCombineUint32ZeroLessThanAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchCombineTestBranchCombineUint32ZeroLessThanAndTest>>(TestFactoryImplVtable::<BranchCombineTestBranchCombineUint32ZeroLessThanAndTest>::new_branch_combine_test_branch_combine_uint32_zero_less_than_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineUint32ZeroLessThanAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_AND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchCombineTestBranchCombineUint32ZeroLessThanAndTestVtable {
    pub destroy: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroLessThanAndTest),
    pub delete: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroLessThanAndTest),
    pub set_up: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroLessThanAndTest),
    pub tear_down: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroLessThanAndTest),
    pub test_body: unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroLessThanAndTest),
    pub setup:
        unsafe fn(*mut BranchCombineTestBranchCombineUint32ZeroLessThanAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchCombineTestBranchCombineUint32ZeroLessThanAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchCombineTestBranchCombineUint32ZeroLessThanAndTestVtable {
        destroy: BranchCombineTestBranchCombineUint32ZeroLessThanAndTest::destroy,
        delete: |p0| unsafe {
            BranchCombineTestBranchCombineUint32ZeroLessThanAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchCombineTestBranchCombineUint32ZeroLessThanAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
