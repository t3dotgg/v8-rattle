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
use crate::lib::string::string;
use crate::src::base::logging::check_eq;
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::raw_machine_assembler::{RawMachineAssembler, RawMachineLabel, RawMachineLabelType};
use crate::src::copies::base::overflowing_math::add_with_wraparound_i32;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::codegen_tester::{
    BinopGen, CompareWrapper, Int32BinopInputShapeTester, RawMachineAssemblerTester,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineWord32EqualZero1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x == 0
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32()
            )
        );
        let eq_constant: i32 = -1033;
        let ne_constant: i32 = 825118;
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::word32_equal(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                p0,
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            ),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), eq_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ne_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if a == 0 { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_3(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineWord32EqualZero_1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 23)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 23), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 23), UniquePtrBranchCombineTestBranchCombineWord32EqualZero1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineWord32EqualZero1Test>, UniquePtrBranchCombineTestBranchCombineWord32EqualZero1Test>(TestFactoryImpl::<BranchCombineTestBranchCombineWord32EqualZero1Test>::new_branch_combine_test_branch_combine_word32_equal_zero_1_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineWord32EqualZero1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineWord32EqualZeroChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with a chain of x == 0 == 0 == 0 ...
        let eq_constant: i32 = -1133;
        let ne_constant: i32 = 815118;
        for k in 0..6i32 {
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int32()
                )
            );
            let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
            rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
            rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
            let mut cond = p0;
            for _ in 0..k {
                cond = RawMachineAssembler::word32_equal(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    cond,
                    RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
                );
            }
            RawMachineAssembler::branch(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                cond,
                &raw mut blocka,
                &raw mut blockb,
                BranchHint::None,
            );
            RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
            RawMachineAssembler::return_(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), eq_constant),
            );
            RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
            RawMachineAssembler::return_(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ne_constant),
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
                check_eq!(expect, CallHelper::<i32>::call_3(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO_CHAIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_word32_equal_zero_chain_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO_CHAIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BranchCombineWord32EqualZero_chain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                44,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrBranchCombineTestBranchCombineWord32EqualZeroChainTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BranchCombineTestBranchCombineWord32EqualZeroChainTest>,
                    UniquePtrBranchCombineTestBranchCombineWord32EqualZeroChainTest,
                >(TestFactoryImpl::<
                    BranchCombineTestBranchCombineWord32EqualZeroChainTest,
                >::new_branch_combine_test_branch_combine_word32_equal_zero_chain_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineWord32EqualZeroChainTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO_CHAIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineInt32LessThanZero1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x < 0
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32()
            )
        );
        let eq_constant: i32 = -1433;
        let ne_constant: i32 = 845118;
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_less_than(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                p0,
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            ),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), eq_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ne_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if a < 0 { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_3(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_LESS_THAN_ZERO_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_less_than_zero_1_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_LESS_THAN_ZERO_1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BranchCombineInt32LessThanZero_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                72,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                72,
            ),
            UniquePtrBranchCombineTestBranchCombineInt32LessThanZero1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BranchCombineTestBranchCombineInt32LessThanZero1Test>,
                    UniquePtrBranchCombineTestBranchCombineInt32LessThanZero1Test,
                >(TestFactoryImpl::<
                    BranchCombineTestBranchCombineInt32LessThanZero1Test,
                >::new_branch_combine_test_branch_combine_int32_less_than_zero_1_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineInt32LessThanZero1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_LESS_THAN_ZERO1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineUint32LessThan100_1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x < 100
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32()
            )
        );
        let eq_constant: i32 = 1471;
        let ne_constant: i32 = 88845718;
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::uint32_less_than(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                p0,
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 100),
            ),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), eq_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ne_constant),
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BranchCombineUint32LessThan100_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                93,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                93,
            ),
            UniquePtrBranchCombineTestBranchCombineUint32LessThan100_1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BranchCombineTestBranchCombineUint32LessThan100_1Test>,
                    UniquePtrBranchCombineTestBranchCombineUint32LessThan100_1Test,
                >(TestFactoryImpl::<
                    BranchCombineTestBranchCombineUint32LessThan100_1Test,
                >::new_branch_combine_test_branch_combine_uint32_less_than100_1_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineUint32LessThan100_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN100_1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x <= 100
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32()
            )
        );
        let eq_constant: i32 = 1479;
        let ne_constant: i32 = 77845719;
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::uint32_less_than_or_equal(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                p0,
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 100),
            ),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), eq_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ne_constant),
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BranchCombineUint32LessThanOrEqual100_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                114,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                114,
            ),
            UniquePtrBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test>,
                        UniquePtrBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test,
                    >(TestFactoryImpl::<
                        BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test,
                    >::new_branch_combine_test_branch_combine_uint32_less_than_or_equal100_1_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN_OR_EQUAL100_1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineZeroLessThanInt32_1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with 0 < x
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32()
            )
        );
        let eq_constant: i32 = -2033;
        let ne_constant: i32 = 225118;
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_less_than(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
                p0,
            ),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), eq_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ne_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if 0 < a { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_3(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_ZERO_LESS_THAN_INT32_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_zero_less_than_int32_1_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_ZERO_LESS_THAN_INT32_1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BranchCombineZeroLessThanInt32_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                135,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrBranchCombineTestBranchCombineZeroLessThanInt32_1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BranchCombineTestBranchCombineZeroLessThanInt32_1Test>,
                    UniquePtrBranchCombineTestBranchCombineZeroLessThanInt32_1Test,
                >(TestFactoryImpl::<
                    BranchCombineTestBranchCombineZeroLessThanInt32_1Test,
                >::new_branch_combine_test_branch_combine_zero_less_than_int32_1_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BranchCombineTestBranchCombineZeroLessThanInt32_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_ZERO_LESS_THAN_INT32_1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineInt32GreaterThanZero1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x > 0
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32()
            )
        );
        let eq_constant: i32 = -1073;
        let ne_constant: i32 = 825178;
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_greater_than(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                p0,
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            ),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), eq_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ne_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if a > 0 { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_3(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_GREATER_THAN_ZERO_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_greater_than_zero_1_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_GREATER_THAN_ZERO_1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32GreaterThanZero_1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 156)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 156), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 156), UniquePtrBranchCombineTestBranchCombineInt32GreaterThanZero1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32GreaterThanZero1Test>, UniquePtrBranchCombineTestBranchCombineInt32GreaterThanZero1Test>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32GreaterThanZero1Test>::new_branch_combine_test_branch_combine_int32_greater_than_zero_1_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32GreaterThanZero1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_GREATER_THAN_ZERO1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineWord32EqualPTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with an Word32Equal.
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let eq_constant: i32 = -1035;
        let ne_constant: i32 = 825018;
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::word32_equal(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), eq_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ne_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineWord32EqualP".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 177)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 177), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 177), UniquePtrBranchCombineTestBranchCombineWord32EqualPTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineWord32EqualPTest>, UniquePtrBranchCombineTestBranchCombineWord32EqualPTest>(TestFactoryImpl::<BranchCombineTestBranchCombineWord32EqualPTest>::new_branch_combine_test_branch_combine_word32_equal_p_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineWord32EqualPTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_P_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineWord32EqualITest {
    pub unsafe fn test_body(this: *mut Self) {
        let eq_constant: i32 = -1135;
        let ne_constant: i32 = 925718;
        for left in 0..2i32 {
            let range = ValueHelper::int32_vector();
            for a in rt::values(range.begin(), range.end()) {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        MachineType::Int32()
                    )
                );
                let p0 = RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), a);
                let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
                rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
                rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
                if left == 1 {
                    RawMachineAssembler::branch(
                        rt::base_after::<CallHelper<i32>, _, _>(m),
                        RawMachineAssembler::word32_equal(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1),
                        &raw mut blocka,
                        &raw mut blockb,
                        BranchHint::None,
                    );
                }
                if left == 0 {
                    RawMachineAssembler::branch(
                        rt::base_after::<CallHelper<i32>, _, _>(m),
                        RawMachineAssembler::word32_equal(rt::base_after::<CallHelper<i32>, _, _>(m), p1, p0),
                        &raw mut blocka,
                        &raw mut blockb,
                        BranchHint::None,
                    );
                }
                RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), eq_constant),
                );
                RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ne_constant),
                );
                let range_2 = ValueHelper::int32_vector();
                for b in rt::values(range_2.begin(), range_2.end()) {
                    let expect: i32 = if a == b { eq_constant } else { ne_constant };
                    check_eq!(expect, CallHelper::<i32>::call_3(m as *mut CallHelper<i32>, b), c"expect == m.Call(b)");
                }
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_I_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_word32_equal_i_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_I_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineWord32EqualI".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 201)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 201), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 201), UniquePtrBranchCombineTestBranchCombineWord32EqualITest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineWord32EqualITest>, UniquePtrBranchCombineTestBranchCombineWord32EqualITest>(TestFactoryImpl::<BranchCombineTestBranchCombineWord32EqualITest>::new_branch_combine_test_branch_combine_word32_equal_i_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineWord32EqualITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_I_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineInt32CmpPTest {
    pub unsafe fn test_body(this: *mut Self) {
        let eq_constant: i32 = -1235;
        let ne_constant: i32 = 725018;
        for op in 0..2i32 {
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int32(),
                    MachineType::Int32()
                )
            );
            let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
            let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
            rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
            rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
            if op == 0 {
                RawMachineAssembler::branch(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    RawMachineAssembler::int32_less_than(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1),
                    &raw mut blocka,
                    &raw mut blockb,
                    BranchHint::None,
                );
            }
            if op == 1 {
                RawMachineAssembler::branch(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    RawMachineAssembler::int32_less_than_or_equal(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1),
                    &raw mut blocka,
                    &raw mut blockb,
                    BranchHint::None,
                );
            }
            RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
            RawMachineAssembler::return_(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), eq_constant),
            );
            RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
            RawMachineAssembler::return_(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ne_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpP".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 229)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 229), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 229), UniquePtrBranchCombineTestBranchCombineInt32CmpPTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32CmpPTest>, UniquePtrBranchCombineTestBranchCombineInt32CmpPTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32CmpPTest>::new_branch_combine_test_branch_combine_int32_cmp_p_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32CmpPTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_P_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineInt32CmpITest {
    pub unsafe fn test_body(this: *mut Self) {
        let eq_constant: i32 = -1175;
        let ne_constant: i32 = 927711;
        for op in 0..2i32 {
            let range = ValueHelper::int32_vector();
            for a in rt::values(range.begin(), range.end()) {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        MachineType::Int32()
                    )
                );
                let p0 = RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), a);
                let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
                rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
                rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
                if op == 0 {
                    RawMachineAssembler::branch(
                        rt::base_after::<CallHelper<i32>, _, _>(m),
                        RawMachineAssembler::int32_less_than(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1),
                        &raw mut blocka,
                        &raw mut blockb,
                        BranchHint::None,
                    );
                }
                if op == 1 {
                    RawMachineAssembler::branch(
                        rt::base_after::<CallHelper<i32>, _, _>(m),
                        RawMachineAssembler::int32_less_than_or_equal(
                            rt::base_after::<CallHelper<i32>, _, _>(m),
                            p0,
                            p1,
                        ),
                        &raw mut blocka,
                        &raw mut blockb,
                        BranchHint::None,
                    );
                }
                RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), eq_constant),
                );
                RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ne_constant),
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
                    check_eq!(expect, CallHelper::<i32>::call_3(m as *mut CallHelper<i32>, b), c"expect == m.Call(b)");
                }
            }
        }
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_I_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_int32_cmp_i_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_I_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpI".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 258)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 258), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 258), UniquePtrBranchCombineTestBranchCombineInt32CmpITest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32CmpITest>, UniquePtrBranchCombineTestBranchCombineInt32CmpITest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32CmpITest>::new_branch_combine_test_branch_combine_int32_cmp_i_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32CmpITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_I_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
        this.base.vptr = rt::table!(CMP_MATERIALIZE_BOOL_GEN_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn gen_(this: *mut Self, m: *mut RawMachineAssemblerTester<i32>, a: *mut Node, b: *mut Node) {
        let mut cond = (*this).w.make_node(m, a, b);
        if (*this).invert {
            cond = RawMachineAssembler::word32_equal(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                cond,
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            );
        }
        RawMachineAssembler::return_(rt::base_after::<CallHelper<i32>, _, _>(m), cond);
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
    pub gen_: unsafe fn(*mut CmpMaterializeBoolGen, *mut RawMachineAssemblerTester<i32>, *mut Node, *mut Node),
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
        this.base.vptr = rt::table!(CMP_BRANCH_GEN_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn gen_(this: *mut Self, m: *mut RawMachineAssemblerTester<i32>, a: *mut Node, b: *mut Node) {
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        let mut cond = (*this).w.make_node(m, a, b);
        if (*this).invert {
            cond = RawMachineAssembler::word32_equal(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                cond,
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            );
        }
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            cond,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        if (*this).true_first {
            RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
            RawMachineAssembler::return_(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), (*this).eq_constant),
            );
            RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
            RawMachineAssembler::return_(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), (*this).ne_constant),
            );
        } else {
            RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
            RawMachineAssembler::return_(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), (*this).ne_constant),
            );
            RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
            RawMachineAssembler::return_(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), (*this).eq_constant),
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
    pub gen_: unsafe fn(*mut CmpBranchGen, *mut RawMachineAssemblerTester<i32>, *mut Node, *mut Node),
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) {
            let mut gen_ = CmpMaterializeBoolGen::new(*(INT32CMP_OPCODES.p() as *mut IrOpcodeValue).add(i), false);
            let mut tester = Int32BinopInputShapeTester::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                &raw mut gen_ as *mut BinopGen,
            );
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpAllInputShapes_materialized".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 344)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 344), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 344), UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest>, UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest>::new_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_materialized_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_MATERIALIZED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) {
            let mut gen_ = CmpMaterializeBoolGen::new(*(INT32CMP_OPCODES.p() as *mut IrOpcodeValue).add(i), true);
            let mut tester = Int32BinopInputShapeTester::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                &raw mut gen_ as *mut BinopGen,
            );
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpAllInputShapes_inverted_materialized".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 353)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 353), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 353), UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest>, UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest>::new_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverted_materialized_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERTED_MATERIALIZED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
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
            let mut tester = Int32BinopInputShapeTester::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                &raw mut gen_ as *mut BinopGen,
            );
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpAllInputShapes_branch_true".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 361)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 361), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 361), UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest>, UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest>::new_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_branch_true_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_TRUE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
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
            let mut tester = Int32BinopInputShapeTester::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                &raw mut gen_ as *mut BinopGen,
            );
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpAllInputShapes_branch_false".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 369)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 369), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 369), UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest>, UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest>::new_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_branch_false_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_FALSE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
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
            let mut tester = Int32BinopInputShapeTester::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                &raw mut gen_ as *mut BinopGen,
            );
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpAllInputShapes_inverse_branch_true".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 378)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 378), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 378), UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest>, UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest>::new_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverse_branch_true_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_TRUE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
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
            let mut tester = Int32BinopInputShapeTester::new(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                &raw mut gen_ as *mut BinopGen,
            );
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpAllInputShapes_inverse_branch_false".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 387)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 387), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 387), UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest>, UniquePtrBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest>::new_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverse_branch_false_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_FALSE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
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
                    m = RawMachineAssemblerTester::<i32>::construct_i32(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                    )
                );
                let a = RawMachineAssembler::load_from_pointer(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    &raw mut input_a as *mut rt::c_void,
                    MachineType::Float64(),
                    0,
                );
                let b = RawMachineAssembler::load_from_pointer(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    &raw mut input_b as *mut rt::c_void,
                    MachineType::Float64(),
                    0,
                );
                rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
                rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
                let mut cond = cmp.make_node(m, a, b);
                if invert != 0 {
                    cond = RawMachineAssembler::word32_equal(
                        rt::base_after::<CallHelper<i32>, _, _>(m),
                        cond,
                        RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
                    );
                }
                RawMachineAssembler::branch(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    cond,
                    &raw mut blocka,
                    &raw mut blockb,
                    BranchHint::None,
                );
                RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), eq_constant),
                );
                RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
                RawMachineAssembler::return_(
                    rt::base_after::<CallHelper<i32>, _, _>(m),
                    RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), ne_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineFloat64Compares".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 395)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 395), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 395), UniquePtrBranchCombineTestBranchCombineFloat64ComparesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineFloat64ComparesTest>, UniquePtrBranchCombineTestBranchCombineFloat64ComparesTest>(TestFactoryImpl::<BranchCombineTestBranchCombineFloat64ComparesTest>::new_branch_combine_test_branch_combine_float64_compares_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineFloat64ComparesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_FLOAT64_COMPARES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineEffectLevelTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that the load doesn't get folded into the branch, as there's a store
        // between them. See http://crbug.com/611976.
        let mut input: i32 = 0;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
            )
        );
        let a = RawMachineAssembler::load_from_pointer(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            &raw mut input as *mut rt::c_void,
            MachineType::Int32(),
            0,
        );
        let compare = RawMachineAssembler::word32_and(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            a,
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 1),
        );
        let equal = RawMachineAssembler::word32_equal(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
        );
        RawMachineAssembler::store_to_pointer(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            &raw mut input as *mut rt::c_void,
            MachineRepresentation::Word32,
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 1),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            equal,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 42),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
        );
        check_eq!(42, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"42 == m.Call()");
    }
}

pub static BRANCH_COMBINE_TEST_BRANCH_COMBINE_EFFECT_LEVEL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_branch_combine_test_branch_combine_effect_level_test_test_info() {
    *BRANCH_COMBINE_TEST_BRANCH_COMBINE_EFFECT_LEVEL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineEffectLevel".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 442)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 442), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 442), UniquePtrBranchCombineTestBranchCombineEffectLevelTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineEffectLevelTest>, UniquePtrBranchCombineTestBranchCombineEffectLevelTest>(TestFactoryImpl::<BranchCombineTestBranchCombineEffectLevelTest>::new_branch_combine_test_branch_combine_effect_level_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineEffectLevelTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_EFFECT_LEVEL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineInt32AddLessThanZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::int32_add(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::int32_less_than(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            add,
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if add_with_wraparound_i32(a, b) < 0 { t_constant } else { f_constant };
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32AddLessThanZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 463)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 463), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 463), UniquePtrBranchCombineTestBranchCombineInt32AddLessThanZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32AddLessThanZeroTest>, UniquePtrBranchCombineTestBranchCombineInt32AddLessThanZeroTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32AddLessThanZeroTest>::new_branch_combine_test_branch_combine_int32_add_less_than_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32AddLessThanZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ADD_LESS_THAN_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::int32_add(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::int32_greater_than_or_equal(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            add,
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if add_with_wraparound_i32(a, b) >= 0 { t_constant } else { f_constant };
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32AddGreaterThanOrEqualZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 490)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 490), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 490), UniquePtrBranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest>, UniquePtrBranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest>::new_branch_combine_test_branch_combine_int32_add_greater_than_or_equal_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32AddGreaterThanOrEqualZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ADD_GREATER_THAN_OR_EQUAL_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::int32_add(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::int32_greater_than(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 > add_with_wraparound_i32(a, b) { t_constant } else { f_constant };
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32ZeroGreaterThanAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 517)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 517), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 517), UniquePtrBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest>, UniquePtrBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest>::new_branch_combine_test_branch_combine_int32_zero_greater_than_add_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::int32_add(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::int32_less_than_or_equal(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let expect: i32 = if 0 <= add_with_wraparound_i32(a, b) { t_constant } else { f_constant };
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32ZeroLessThanOrEqualAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 544)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 544), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 544), UniquePtrBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest>, UniquePtrBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest>::new_branch_combine_test_branch_combine_int32_zero_less_than_or_equal_add_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::int32_add(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::uint32_less_than_or_equal(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            add,
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32AddLessThanOrEqualZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 571)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 571), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 571), UniquePtrBranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest>, UniquePtrBranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest>(TestFactoryImpl::<BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest>::new_branch_combine_test_branch_combine_uint32_add_less_than_or_equal_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineUint32AddLessThanOrEqualZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ADD_LESS_THAN_OR_EQUAL_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::int32_add(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::uint32_greater_than(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            add,
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32AddGreaterThanZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 597)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 597), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 597), UniquePtrBranchCombineTestBranchCombineUint32AddGreaterThanZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest>, UniquePtrBranchCombineTestBranchCombineUint32AddGreaterThanZeroTest>(TestFactoryImpl::<BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest>::new_branch_combine_test_branch_combine_uint32_add_greater_than_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineUint32AddGreaterThanZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ADD_GREATER_THAN_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::int32_add(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::uint32_greater_than_or_equal(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32ZeroGreaterThanOrEqualAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 623)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 623), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 623), UniquePtrBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest>, UniquePtrBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest>(TestFactoryImpl::<BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest>::new_branch_combine_test_branch_combine_uint32_zero_greater_than_or_equal_add_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineUint32ZeroLessThanAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::int32_add(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::uint32_less_than(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32ZeroLessThanAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 649)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 649), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 649), UniquePtrBranchCombineTestBranchCombineUint32ZeroLessThanAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineUint32ZeroLessThanAddTest>, UniquePtrBranchCombineTestBranchCombineUint32ZeroLessThanAddTest>(TestFactoryImpl::<BranchCombineTestBranchCombineUint32ZeroLessThanAddTest>::new_branch_combine_test_branch_combine_uint32_zero_less_than_add_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineUint32ZeroLessThanAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineWord32AndLessThanZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::word32_and(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::int32_less_than(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            add,
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineWord32AndLessThanZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 675)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 675), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 675), UniquePtrBranchCombineTestBranchCombineWord32AndLessThanZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineWord32AndLessThanZeroTest>, UniquePtrBranchCombineTestBranchCombineWord32AndLessThanZeroTest>(TestFactoryImpl::<BranchCombineTestBranchCombineWord32AndLessThanZeroTest>::new_branch_combine_test_branch_combine_word32_and_less_than_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineWord32AndLessThanZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_AND_LESS_THAN_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::word32_and(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::int32_greater_than_or_equal(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            add,
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineWord32AndGreaterThanOrEqualZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 701)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 701), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 701), UniquePtrBranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest>, UniquePtrBranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest>(TestFactoryImpl::<BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest>::new_branch_combine_test_branch_combine_word32_and_greater_than_or_equal_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineWord32AndGreaterThanOrEqualZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_AND_GREATER_THAN_OR_EQUAL_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::word32_and(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::int32_greater_than(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32ZeroGreaterThanAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 727)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 727), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 727), UniquePtrBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest>, UniquePtrBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest>::new_branch_combine_test_branch_combine_int32_zero_greater_than_and_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::word32_and(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::int32_less_than_or_equal(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32ZeroLessThanOrEqualAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 753)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 753), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 753), UniquePtrBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest>, UniquePtrBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest>(TestFactoryImpl::<BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest>::new_branch_combine_test_branch_combine_int32_zero_less_than_or_equal_and_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::word32_and(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::uint32_less_than_or_equal(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            add,
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32AndLessThanOrEqualZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 779)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 779), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 779), UniquePtrBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest>, UniquePtrBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest>(TestFactoryImpl::<BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest>::new_branch_combine_test_branch_combine_uint32_and_less_than_or_equal_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_LESS_THAN_OR_EQUAL_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::word32_and(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::uint32_greater_than(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            add,
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32AndGreaterThanZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 805)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 805), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 805), UniquePtrBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest>, UniquePtrBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest>(TestFactoryImpl::<BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest>::new_branch_combine_test_branch_combine_uint32_and_greater_than_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineUint32AndGreaterThanZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_GREATER_THAN_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::word32_and(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::uint32_greater_than_or_equal(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32ZeroGreaterThanOrEqualAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 831)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 831), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 831), UniquePtrBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest>, UniquePtrBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest>(TestFactoryImpl::<BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest>::new_branch_combine_test_branch_combine_uint32_zero_greater_than_or_equal_and_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl BranchCombineTestBranchCombineUint32ZeroLessThanAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        let add = RawMachineAssembler::word32_and(rt::base_after::<CallHelper<i32>, _, _>(m), p0, p1);
        let compare = RawMachineAssembler::uint32_less_than(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
            add,
        );
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            compare,
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blocka);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), t_constant),
        );
        RawMachineAssembler::bind(rt::base_after::<CallHelper<i32>, _, _>(m), &raw mut blockb);
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), f_constant),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32ZeroLessThanAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 857)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 857), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-combine-unittest.cc".as_ptr(), 857), UniquePtrBranchCombineTestBranchCombineUint32ZeroLessThanAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BranchCombineTestBranchCombineUint32ZeroLessThanAndTest>, UniquePtrBranchCombineTestBranchCombineUint32ZeroLessThanAndTest>(TestFactoryImpl::<BranchCombineTestBranchCombineUint32ZeroLessThanAndTest>::new_branch_combine_test_branch_combine_uint32_zero_less_than_and_test())).0) as *mut TestFactoryBase)
    };
}

impl BranchCombineTestBranchCombineUint32ZeroLessThanAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
