// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-branch-combine-unittest.cc

use crate::lib::memory::{
    UniquePtrTurboshaftBranchCombineTestBranchCombineEffectLevelTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineFloat64ComparesTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpITest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpPTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test,
    UniquePtrTurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test,
    UniquePtrTurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineWord32EqualITest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineWord32EqualPTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test,
    UniquePtrTurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest,
    UniquePtrTurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::check_eq;
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer;
use crate::src::compiler::turboshaft::index::{ConstOrV, OpIndex, V, Word32};
use crate::src::copies::base::overflowing_math::add_with_wraparound_i32;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{
    BinopGen, CompareWrapper, Int32BinopInputShapeTester, RawMachineAssemblerTester, TurboshaftComparison,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerLoadStoreSimplificationReducer_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub static INT32CMP_OPCODES: rt::Global<[TurboshaftComparison; 5]> = rt::Global::new([
    TurboshaftComparison::Word32Equal,
    TurboshaftComparison::Int32LessThan,
    TurboshaftComparison::Int32LessThanOrEqual,
    TurboshaftComparison::Uint32LessThan,
    TurboshaftComparison::Uint32LessThanOrEqual,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x == 0
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_zone(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32()
            )
        );
        let eq_constant: i32 = -1033;
        let ne_constant: i32 = 825118;
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ConstOrV::<Word32, u32>::from_op_index(p0),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        0,
                    ),
                ),
            ),
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                eq_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ne_constant,
            )
            .base,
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BranchCombineWord32EqualZero_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                22,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                22,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                22,
            ),
            UniquePtrTurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test>,
                        UniquePtrTurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test,
                    >(TestFactoryImpl::<
                        TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test,
                    >::new_turboshaft_branch_combine_test_branch_combine_word32_equal_zero_1_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32EqualZero1TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO1_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineWord32EqualZero1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineWord32EqualZero1TestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineWord32EqualZero1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with a chain of x == 0 == 0 == 0 ...
        let eq_constant: i32 = -1133;
        let ne_constant: i32 = 815118;
        for k in 0..6i32 {
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_zone(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int32()
                )
            );
            let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
            let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
            let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
            let mut cond = V::<Word32>::from_op_index(p0);
            for _ in 0..k {
                cond = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ConstOrV::<Word32, u32>::from_v(cond),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                            &raw mut (*m).base_assembler.base_reducer_stack
                                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                            0,
                        ),
                    ),
                );
            }
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                cond,
                blocka,
                blockb,
                BranchHint::None,
            );
            AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    eq_constant,
                )
                .base,
            );
            AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ne_constant,
                )
                .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO_CHAIN_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_word32_equal_zero_chain_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO_CHAIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineWord32EqualZero_chain".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 43)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 43), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 43), UniquePtrTurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest>::new_turboshaft_branch_combine_test_branch_combine_word32_equal_zero_chain_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO_CHAIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_ZERO_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineWord32EqualZeroChainTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x < 0
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_zone(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32()
            )
        );
        let eq_constant: i32 = -1433;
        let ne_constant: i32 = 845118;
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ConstOrV::<Word32, u32>::from_op_index(p0),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        0,
                    ),
                ),
            ),
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                eq_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ne_constant,
            )
            .base,
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if a < 0 { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_3(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_LESS_THAN_ZERO_1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_less_than_zero_1_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_LESS_THAN_ZERO_1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32LessThanZero_1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 71)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 71), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 71), UniquePtrTurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test>, UniquePtrTurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test>::new_turboshaft_branch_combine_test_branch_combine_int32_less_than_zero_1_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_LESS_THAN_ZERO1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_LESS_THAN_ZERO1_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1TestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineInt32LessThanZero1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x < 100
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_zone(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32()
            )
        );
        let eq_constant: i32 = 1471;
        let ne_constant: i32 = 88845718;
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::uint32_less_than(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ConstOrV::<Word32, u32>::from_op_index(p0),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        100,
                    ),
                ),
            ),
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                eq_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ne_constant,
            )
            .base,
        );
        let range = ValueHelper::uint32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if a < 100 { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_u32(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN100_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_uint32_less_than100_1_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN100_1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BranchCombineUint32LessThan100_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                92,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                92,
            ),
            UniquePtrTurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test>,
                        UniquePtrTurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test,
                    >(TestFactoryImpl::<
                        TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test,
                    >::new_turboshaft_branch_combine_test_branch_combine_uint32_less_than100_1_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN100_1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN100_1_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1TestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineUint32LessThan100_1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x <= 100
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_zone(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32()
            )
        );
        let eq_constant: i32 = 1479;
        let ne_constant: i32 = 77845719;
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::uint32_less_than_or_equal(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ConstOrV::<Word32, u32>::from_op_index(p0),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        100,
                    ),
                ),
            ),
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                eq_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ne_constant,
            )
            .base,
        );
        let range = ValueHelper::uint32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if a <= 100 { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_u32(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN_OR_EQUAL100_1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_uint32_less_than_or_equal100_1_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN_OR_EQUAL100_1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32LessThanOrEqual100_1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 113)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 113), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 113), UniquePtrTurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test>, UniquePtrTurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test>::new_turboshaft_branch_combine_test_branch_combine_uint32_less_than_or_equal100_1_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN_OR_EQUAL100_1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_LESS_THAN_OR_EQUAL100_1_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1TestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineUint32LessThanOrEqual100_1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with 0 < x
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_zone(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32()
            )
        );
        let eq_constant: i32 = -2033;
        let ne_constant: i32 = 225118;
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        0,
                    ),
                ),
                ConstOrV::<Word32, u32>::from_op_index(p0),
            ),
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                eq_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ne_constant,
            )
            .base,
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if 0 < a { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_3(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_ZERO_LESS_THAN_INT32_1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_zero_less_than_int32_1_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_ZERO_LESS_THAN_INT32_1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineZeroLessThanInt32_1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 134)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 134), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 134), UniquePtrTurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test>, UniquePtrTurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test>::new_turboshaft_branch_combine_test_branch_combine_zero_less_than_int32_1_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_ZERO_LESS_THAN_INT32_1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_ZERO_LESS_THAN_INT32_1_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1TestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineZeroLessThanInt32_1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with x > 0
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_zone(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32()
            )
        );
        let eq_constant: i32 = -1073;
        let ne_constant: i32 = 825178;
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            RawMachineAssemblerTester::<i32>::int32_greater_than(
                m,
                V::<Word32>::from_op_index(p0),
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    0,
                ),
            ),
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                eq_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ne_constant,
            )
            .base,
        );
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let expect: i32 = if a > 0 { eq_constant } else { ne_constant };
            check_eq!(expect, CallHelper::<i32>::call_3(m as *mut CallHelper<i32>, a), c"expect == m.Call(a)");
        }
    }
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_GREATER_THAN_ZERO_1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_greater_than_zero_1_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_GREATER_THAN_ZERO_1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32GreaterThanZero_1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 155)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 155), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 155), UniquePtrTurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test>, UniquePtrTurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test>::new_turboshaft_branch_combine_test_branch_combine_int32_greater_than_zero_1_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_GREATER_THAN_ZERO1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_GREATER_THAN_ZERO1_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1TestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineInt32GreaterThanZero1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32EqualPTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineWord32EqualPTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test combining a branch with an Word32Equal.
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let eq_constant: i32 = -1035;
        let ne_constant: i32 = 825018;
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ConstOrV::<Word32, u32>::from_op_index(p0),
                ConstOrV::<Word32, u32>::from_op_index(p1),
            ),
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                eq_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ne_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_P_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_word32_equal_p_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_P_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineWord32EqualP".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 176)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 176), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 176), UniquePtrTurboshaftBranchCombineTestBranchCombineWord32EqualPTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineWord32EqualPTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineWord32EqualPTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineWord32EqualPTest>::new_turboshaft_branch_combine_test_branch_combine_word32_equal_p_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineWord32EqualPTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_P_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32EqualPTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualPTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualPTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualPTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualPTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualPTest),
    pub setup:
        unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualPTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_P_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineWord32EqualPTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineWord32EqualPTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineWord32EqualPTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineWord32EqualPTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineWord32EqualPTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32EqualITest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineWord32EqualITest {
    pub unsafe fn test_body(this: *mut Self) {
        let eq_constant: i32 = -1135;
        let ne_constant: i32 = 925718;
        for left in 0..2i32 {
            let range = ValueHelper::int32_vector();
            for a in rt::values(range.begin(), range.end()) {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct_zone(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        MachineType::Int32()
                    )
                );
                let p0 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    a,
                )
                .base;
                let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
                let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
                let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
                if left == 1 {
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(
                            &raw mut (*m).base_assembler.base_reducer_stack
                                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                            ConstOrV::<Word32, u32>::from_op_index(p0),
                            ConstOrV::<Word32, u32>::from_op_index(p1),
                        ),
                        blocka,
                        blockb,
                        BranchHint::None,
                    );
                }
                if left == 0 {
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(
                            &raw mut (*m).base_assembler.base_reducer_stack
                                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                            ConstOrV::<Word32, u32>::from_op_index(p1),
                            ConstOrV::<Word32, u32>::from_op_index(p0),
                        ),
                        blocka,
                        blockb,
                        BranchHint::None,
                    );
                }
                AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        eq_constant,
                    )
                    .base,
                );
                AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        ne_constant,
                    )
                    .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_I_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_word32_equal_i_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_I_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineWord32EqualI".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 200)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 200), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 200), UniquePtrTurboshaftBranchCombineTestBranchCombineWord32EqualITest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineWord32EqualITest>, UniquePtrTurboshaftBranchCombineTestBranchCombineWord32EqualITest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineWord32EqualITest>::new_turboshaft_branch_combine_test_branch_combine_word32_equal_i_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineWord32EqualITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_I_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32EqualITestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualITest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualITest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualITest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualITest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualITest),
    pub setup:
        unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32EqualITest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_EQUAL_I_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineWord32EqualITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineWord32EqualITestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineWord32EqualITest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineWord32EqualITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineWord32EqualITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpPTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpPTest {
    pub unsafe fn test_body(this: *mut Self) {
        let eq_constant: i32 = -1235;
        let ne_constant: i32 = 725018;
        for op in 0..2i32 {
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_isolate(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int32(),
                    MachineType::Int32()
                )
            );
            let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
            let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
            let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
            let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
            if op == 0 {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        ConstOrV::<Word32, u32>::from_op_index(p0),
                        ConstOrV::<Word32, u32>::from_op_index(p1),
                    ),
                    blocka,
                    blockb,
                    BranchHint::None,
                );
            }
            if op == 1 {
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than_or_equal(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        ConstOrV::<Word32, u32>::from_op_index(p0),
                        ConstOrV::<Word32, u32>::from_op_index(p1),
                    ),
                    blocka,
                    blockb,
                    BranchHint::None,
                );
            }
            AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    eq_constant,
                )
                .base,
            );
            AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    ne_constant,
                )
                .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_P_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_cmp_p_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_P_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BranchCombineInt32CmpP".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                228,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                228,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                228,
            ),
            UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpPTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32CmpPTest>,
                    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpPTest,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTestBranchCombineInt32CmpPTest,
                >::new_turboshaft_branch_combine_test_branch_combine_int32_cmp_p_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpPTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_P_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpPTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpPTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpPTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpPTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpPTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpPTest),
    pub setup:
        unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpPTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_P_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32CmpPTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineInt32CmpPTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineInt32CmpPTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineInt32CmpPTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineInt32CmpPTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpITest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpITest {
    pub unsafe fn test_body(this: *mut Self) {
        let eq_constant: i32 = -1175;
        let ne_constant: i32 = 927711;
        for op in 0..2i32 {
            let range = ValueHelper::int32_vector();
            for a in rt::values(range.begin(), range.end()) {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct_zone(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        MachineType::Int32()
                    )
                );
                let p0 = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    a,
                )
                .base;
                let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
                let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
                let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
                if op == 0 {
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than(
                            &raw mut (*m).base_assembler.base_reducer_stack
                                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                            ConstOrV::<Word32, u32>::from_op_index(p0),
                            ConstOrV::<Word32, u32>::from_op_index(p1),
                        ),
                        blocka,
                        blockb,
                        BranchHint::None,
                    );
                }
                if op == 1 {
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer, AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than_or_equal(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer, ConstOrV::<Word32, u32>::from_op_index(p0), ConstOrV::<Word32, u32>::from_op_index(p1)), blocka, blockb, BranchHint::None);
                }
                AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        eq_constant,
                    )
                    .base,
                );
                AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        ne_constant,
                    )
                    .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_I_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_cmp_i_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_I_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BranchCombineInt32CmpI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                257,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                257,
            ),
            UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpITest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32CmpITest>,
                    UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpITest,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTestBranchCombineInt32CmpITest,
                >::new_turboshaft_branch_combine_test_branch_combine_int32_cmp_i_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_I_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpITestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpITest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpITest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpITest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpITest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpITest),
    pub setup:
        unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpITest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_I_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32CmpITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineInt32CmpITestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineInt32CmpITest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineInt32CmpITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineInt32CmpITest::test_body,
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
    pub unsafe fn new(op: TurboshaftComparison, i: bool) -> Self {
        let mut this = Self { base: BinopGen::new(), w: CompareWrapper::new(op), invert: i };
        this.base.vptr = rt::table!(CMP_MATERIALIZE_BOOL_GEN_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn gen_(this: *mut Self, m: *mut RawMachineAssemblerTester<i32>, a: OpIndex, b: OpIndex) {
        let mut cond = (*this)
            .w
            .make_node_ptr(
                if m.is_null() {
                    std::ptr::null_mut::<AssemblerLoadStoreSimplificationReducer_2>()
                } else {
                    &raw mut (*m).base_assembler
                },
                a,
                b,
            )
            .base;
        if (*this).invert {
            cond = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ConstOrV::<Word32, u32>::from_op_index(cond),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        0,
                    ),
                ),
            )
            .base;
        }
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            cond,
        );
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
    pub gen_: unsafe fn(*mut CmpMaterializeBoolGen, *mut RawMachineAssemblerTester<i32>, u32, u32),
    pub expected: unsafe fn(*mut CmpMaterializeBoolGen, i32, i32) -> i32,
    pub destroy: unsafe fn(*mut CmpMaterializeBoolGen),
    pub delete: unsafe fn(*mut CmpMaterializeBoolGen),
}

pub static CMP_MATERIALIZE_BOOL_GEN_VTABLE: rt::Const<(rt::VTable<CmpMaterializeBoolGenVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CmpMaterializeBoolGenVtable {
            gen_: |p0, p1, p2, p3| unsafe {
                CmpMaterializeBoolGen::gen_(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
            },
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
    pub unsafe fn new(op: TurboshaftComparison, i: bool, t: bool, eq: i32, ne: i32) -> Self {
        let mut this = Self {
            base: BinopGen::new(),
            w: CompareWrapper::new(op),
            invert: i,
            true_first: t,
            eq_constant: eq,
            ne_constant: ne,
        };
        this.base.vptr = rt::table!(CMP_BRANCH_GEN_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn gen_(this: *mut Self, m: *mut RawMachineAssemblerTester<i32>, a: OpIndex, b: OpIndex) {
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let mut cond = (*this).w.make_node_ptr(
            if m.is_null() {
                std::ptr::null_mut::<AssemblerLoadStoreSimplificationReducer_2>()
            } else {
                &raw mut (*m).base_assembler
            },
            a,
            b,
        );
        if (*this).invert {
            cond = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ConstOrV::<Word32, u32>::from_v(cond),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        0,
                    ),
                ),
            );
        }
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            cond,
            blocka,
            blockb,
            BranchHint::None,
        );
        if (*this).true_first {
            AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    (*this).eq_constant,
                )
                .base,
            );
            AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    (*this).ne_constant,
                )
                .base,
            );
        } else {
            AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    (*this).ne_constant,
                )
                .base,
            );
            AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    (*this).eq_constant,
                )
                .base,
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
    pub gen_: unsafe fn(*mut CmpBranchGen, *mut RawMachineAssemblerTester<i32>, u32, u32),
    pub expected: unsafe fn(*mut CmpBranchGen, i32, i32) -> i32,
    pub destroy: unsafe fn(*mut CmpBranchGen),
    pub delete: unsafe fn(*mut CmpBranchGen),
}

pub static CMP_BRANCH_GEN_VTABLE: rt::Const<(rt::VTable<CmpBranchGenVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CmpBranchGenVtable {
        gen_: |p0, p1, p2, p3| unsafe { CmpBranchGen::gen_(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3)) },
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
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) {
            let mut gen_ =
                CmpMaterializeBoolGen::new(*(INT32CMP_OPCODES.p() as *mut TurboshaftComparison).add(i), false);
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_MATERIALIZED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_materialized_test_test_info()
 {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_MATERIALIZED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpAllInputShapes_materialized".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 345)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 345), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 345), UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest>::new_turboshaft_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_materialized_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(
            TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_MATERIALIZED_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_MATERIALIZED_TEST_VTABLE:
    rt::Const<(rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTestVtable {
            destroy: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest::destroy,
            delete: |p0| unsafe {
                TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesMaterializedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) {
            let mut gen_ =
                CmpMaterializeBoolGen::new(*(INT32CMP_OPCODES.p() as *mut TurboshaftComparison).add(i), true);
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERTED_MATERIALIZED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverted_materialized_test_test_info()
 {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERTED_MATERIALIZED_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpAllInputShapes_inverted_materialized".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 354)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 354), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 354), UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest>::new_turboshaft_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverted_materialized_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(
            TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERTED_MATERIALIZED_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest),
    pub tear_down:
        unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest),
    pub test_body:
        unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERTED_MATERIALIZED_TEST_VTABLE: rt::Const<(rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTestVtable { destroy: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest::destroy, delete: |p0| unsafe {
        TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInvertedMaterializedTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(INT32CMP_OPCODES.p() as *mut TurboshaftComparison).offset(i as isize),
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_TRUE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_branch_true_test_test_info()
 {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_TRUE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpAllInputShapes_branch_true".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 363)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 363), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 363), UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest>::new_turboshaft_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_branch_true_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(
            TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_TRUE_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_TRUE_TEST_VTABLE: rt::Const<
    (rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchTrueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(INT32CMP_OPCODES.p() as *mut TurboshaftComparison).offset(i as isize),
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_FALSE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_branch_false_test_test_info()
 {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_FALSE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpAllInputShapes_branch_false".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 372)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 372), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 372), UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest>::new_turboshaft_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_branch_false_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(
            TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_FALSE_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_BRANCH_FALSE_TEST_VTABLE:
    rt::Const<(rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTestVtable {
            destroy: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest::destroy,
            delete: |p0| unsafe {
                TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesBranchFalseTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(INT32CMP_OPCODES.p() as *mut TurboshaftComparison).offset(i as isize),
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_TRUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverse_branch_true_test_test_info()
 {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_TRUE_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpAllInputShapes_inverse_branch_true".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 381)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 381), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 381), UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest>::new_turboshaft_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverse_branch_true_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(
            TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_TRUE_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_TRUE_TEST_VTABLE:
    rt::Const<(rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTestVtable {
            destroy: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest::destroy,
            delete: |p0| unsafe {
                TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchTrueTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: i32 = 0;
        while i < rt::len(INT32CMP_OPCODES.p()) as i32 {
            let mut gen_ = CmpBranchGen::new(
                *(INT32CMP_OPCODES.p() as *mut TurboshaftComparison).offset(i as isize),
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_FALSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverse_branch_false_test_test_info()
 {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_FALSE_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32CmpAllInputShapes_inverse_branch_false".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 390)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 390), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 390), UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest>::new_turboshaft_branch_combine_test_branch_combine_int32_cmp_all_input_shapes_inverse_branch_false_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(
            TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_FALSE_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_CMP_ALL_INPUT_SHAPES_INVERSE_BRANCH_FALSE_TEST_VTABLE:
    rt::Const<(rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTestVtable {
            destroy: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest::destroy,
            delete: |p0| unsafe {
                TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TurboshaftBranchCombineTestBranchCombineInt32CmpAllInputShapesInverseBranchFalseTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let inf: f64 = f64::INFINITY;
        let nan: f64 = f64::NAN;
        let mut inputs: [f64; 6] = [0.0, 1.0, -1.0, -inf, inf, nan];
        let eq_constant: i32 = -1733;
        let ne_constant: i32 = 915118;
        let mut input_a: f64 = 0.0;
        let mut input_b: f64 = 0.0;
        let mut cmps: [CompareWrapper; 3] = [
            CompareWrapper::new(TurboshaftComparison::Float64Equal),
            CompareWrapper::new(TurboshaftComparison::Float64LessThan),
            CompareWrapper::new(TurboshaftComparison::Float64LessThanOrEqual),
        ];
        let mut c: usize = 0;
        while c < arraysize!(cmps) {
            let cmp = *(&raw mut cmps as *mut CompareWrapper).add(c);
            for invert in 0..2i32 {
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                    )
                );
                let a = RawMachineAssemblerTester::<i32>::load_from_pointer(
                    m,
                    &raw mut input_a as *mut rt::c_void,
                    MachineType::Float64(),
                    0,
                );
                let b = RawMachineAssemblerTester::<i32>::load_from_pointer(
                    m,
                    &raw mut input_b as *mut rt::c_void,
                    MachineType::Float64(),
                    0,
                );
                let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
                let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
                let mut cond = cmp.make_node_ptr(&raw mut (*m).base_assembler, a, b);
                if invert != 0 {
                    cond = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer, ConstOrV::<Word32, u32>::from_v(cond), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer, 0)));
                }
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    cond,
                    blocka,
                    blockb,
                    BranchHint::None,
                );
                AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        eq_constant,
                    )
                    .base,
                );
                AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        ne_constant,
                    )
                    .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_FLOAT64_COMPARES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_float64_compares_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_FLOAT64_COMPARES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineFloat64Compares".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 398)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 398), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 398), UniquePtrTurboshaftBranchCombineTestBranchCombineFloat64ComparesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineFloat64ComparesTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest>::new_turboshaft_branch_combine_test_branch_combine_float64_compares_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_FLOAT64_COMPARES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineFloat64ComparesTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_FLOAT64_COMPARES_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineFloat64ComparesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineFloat64ComparesTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineFloat64ComparesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineEffectLevelTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineEffectLevelTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that the load doesn't get folded into the branch, as there's a store
        // between them. See http://crbug.com/611976.
        let mut input: i32 = 0;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
            )
        );
        let a = RawMachineAssemblerTester::<i32>::load_from_pointer(
            m,
            &raw mut input as *mut rt::c_void,
            MachineType::Int32(),
            0,
        );
        let compare = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(a),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    1,
                ),
            ),
        );
        let equal = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_equal(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(compare),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    0,
                ),
            ),
        );
        RawMachineAssemblerTester::<i32>::store_to_pointer(
            m,
            &raw mut input as *mut rt::c_void,
            MachineRepresentation::Word32,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                1,
            )
            .base,
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            equal,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                42,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                0,
            )
            .base,
        );
        check_eq!(42, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"42 == m.Call()");
    }
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_EFFECT_LEVEL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_effect_level_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_EFFECT_LEVEL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BranchCombineEffectLevel".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                446,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(),
                446,
            ),
            UniquePtrTurboshaftBranchCombineTestBranchCombineEffectLevelTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineEffectLevelTest>,
                    UniquePtrTurboshaftBranchCombineTestBranchCombineEffectLevelTest,
                >(TestFactoryImpl::<
                    TurboshaftBranchCombineTestBranchCombineEffectLevelTest,
                >::new_turboshaft_branch_combine_test_branch_combine_effect_level_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftBranchCombineTestBranchCombineEffectLevelTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_EFFECT_LEVEL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineEffectLevelTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineEffectLevelTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineEffectLevelTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineEffectLevelTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineEffectLevelTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineEffectLevelTest),
    pub setup:
        unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineEffectLevelTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_EFFECT_LEVEL_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineEffectLevelTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineEffectLevelTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineEffectLevelTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineEffectLevelTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineEffectLevelTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_add(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(add),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    0,
                ),
            ),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_ADD_LESS_THAN_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_word32_add_less_than_zero_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_ADD_LESS_THAN_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineWord32AddLessThanZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 467)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 467), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 467), UniquePtrTurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest>::new_turboshaft_branch_combine_test_branch_combine_word32_add_less_than_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_ADD_LESS_THAN_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_ADD_LESS_THAN_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineWord32AddLessThanZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_add(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = RawMachineAssemblerTester::<i32>::int32_greater_than_or_equal(
            m,
            V::<Word32>::from_op_index(add),
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                0,
            ),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_ADD_GREATER_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_word32_add_greater_than_or_equal_zero_test_test_info()
{
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_ADD_GREATER_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineWord32AddGreaterThanOrEqualZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 495)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 495), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 495), UniquePtrTurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest>::new_turboshaft_branch_combine_test_branch_combine_word32_add_greater_than_or_equal_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_ADD_GREATER_THAN_OR_EQUAL_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_ADD_GREATER_THAN_OR_EQUAL_ZERO_TEST_VTABLE: rt::Const<
    (rt::VTable<TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineWord32AddGreaterThanOrEqualZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_add(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = RawMachineAssemblerTester::<i32>::int32_greater_than(
            m,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                0,
            ),
            V::<Word32>::from_op_index(add),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_ADD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_zero_greater_than_add_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_ADD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32ZeroGreaterThanAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 522)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 522), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 522), UniquePtrTurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest>::new_turboshaft_branch_combine_test_branch_combine_int32_zero_greater_than_add_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_add(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than_or_equal(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    0,
                ),
            ),
            ConstOrV::<Word32, u32>::from_op_index(add),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_ADD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_zero_less_than_or_equal_add_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_ADD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32ZeroLessThanOrEqualAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 549)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 549), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 549), UniquePtrTurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest>::new_turboshaft_branch_combine_test_branch_combine_int32_zero_less_than_or_equal_add_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_add(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare =
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::uint32_less_than_or_equal(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ConstOrV::<Word32, u32>::from_op_index(add),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        0,
                    ),
                ),
            );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_U_WORD32_ADD_LESS_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_u_word32_add_less_than_or_equal_zero_test_test_info()
{
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_U_WORD32_ADD_LESS_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUWord32AddLessThanOrEqualZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 577)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 577), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 577), UniquePtrTurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest>::new_turboshaft_branch_combine_test_branch_combine_u_word32_add_less_than_or_equal_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_U_WORD32_ADD_LESS_THAN_OR_EQUAL_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_U_WORD32_ADD_LESS_THAN_OR_EQUAL_ZERO_TEST_VTABLE: rt::Const<
    (rt::VTable<TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineUWord32AddLessThanOrEqualZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_add(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = RawMachineAssemblerTester::<i32>::uint32_greater_than(
            m,
            V::<Word32>::from_op_index(add),
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                0,
            ),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_U_WORD32_ADD_GREATER_THAN_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_u_word32_add_greater_than_zero_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_U_WORD32_ADD_GREATER_THAN_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUWord32AddGreaterThanZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 603)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 603), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 603), UniquePtrTurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest>::new_turboshaft_branch_combine_test_branch_combine_u_word32_add_greater_than_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_U_WORD32_ADD_GREATER_THAN_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_U_WORD32_ADD_GREATER_THAN_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineUWord32AddGreaterThanZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_add(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = RawMachineAssemblerTester::<i32>::uint32_greater_than_or_equal(
            m,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                0,
            ),
            V::<Word32>::from_op_index(add),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_ADD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_uint32_zero_greater_than_or_equal_add_test_test_info()
{
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_ADD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32ZeroGreaterThanOrEqualAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 630)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 630), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 630), UniquePtrTurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest>::new_turboshaft_branch_combine_test_branch_combine_uint32_zero_greater_than_or_equal_add_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_ADD_TEST_VTABLE: rt::Const<
    (rt::VTable<TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_add(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::uint32_less_than(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    0,
                ),
            ),
            ConstOrV::<Word32, u32>::from_op_index(add),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_ADD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_uint32_zero_less_than_add_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_ADD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32ZeroLessThanAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 656)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 656), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 656), UniquePtrTurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest>::new_turboshaft_branch_combine_test_branch_combine_uint32_zero_less_than_add_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(add),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    0,
                ),
            ),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_BITWISE_AND_LESS_THAN_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_word32_bitwise_and_less_than_zero_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_BITWISE_AND_LESS_THAN_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineWord32BitwiseAndLessThanZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 682)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 682), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 682), UniquePtrTurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest>::new_turboshaft_branch_combine_test_branch_combine_word32_bitwise_and_less_than_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_BITWISE_AND_LESS_THAN_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_BITWISE_AND_LESS_THAN_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndLessThanZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = RawMachineAssemblerTester::<i32>::int32_greater_than_or_equal(
            m,
            V::<Word32>::from_op_index(add),
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                0,
            ),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_BITWISE_AND_GREATER_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_word32_bitwise_and_greater_than_or_equal_zero_test_test_info()
 {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_BITWISE_AND_GREATER_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineWord32BitwiseAndGreaterThanOrEqualZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 709)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 709), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 709), UniquePtrTurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest>::new_turboshaft_branch_combine_test_branch_combine_word32_bitwise_and_greater_than_or_equal_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(
            TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_BITWISE_AND_GREATER_THAN_OR_EQUAL_ZERO_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_WORD32_BITWISE_AND_GREATER_THAN_OR_EQUAL_ZERO_TEST_VTABLE:
    rt::Const<(rt::VTable<TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTestVtable {
            destroy: TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest::destroy,
            delete: |p0| unsafe {
                TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TurboshaftBranchCombineTestBranchCombineWord32BitwiseAndGreaterThanOrEqualZeroTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = RawMachineAssemblerTester::<i32>::int32_greater_than(
            m,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                0,
            ),
            V::<Word32>::from_op_index(add),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_AND_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_zero_greater_than_and_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32ZeroGreaterThanAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 735)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 735), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 735), UniquePtrTurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest>::new_turboshaft_branch_combine_test_branch_combine_int32_zero_greater_than_and_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_GREATER_THAN_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineInt32ZeroGreaterThanAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::int32_less_than_or_equal(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    0,
                ),
            ),
            ConstOrV::<Word32, u32>::from_op_index(add),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_AND_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_int32_zero_less_than_or_equal_and_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineInt32ZeroLessThanOrEqualAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 761)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 761), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 761), UniquePtrTurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest>::new_turboshaft_branch_combine_test_branch_combine_int32_zero_less_than_or_equal_and_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_INT32_ZERO_LESS_THAN_OR_EQUAL_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineInt32ZeroLessThanOrEqualAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare =
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::uint32_less_than_or_equal(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                ConstOrV::<Word32, u32>::from_op_index(add),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                        &raw mut (*m).base_assembler.base_reducer_stack
                            as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                        0,
                    ),
                ),
            );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_LESS_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_uint32_and_less_than_or_equal_zero_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_LESS_THAN_OR_EQUAL_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32AndLessThanOrEqualZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 787)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 787), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 787), UniquePtrTurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest>::new_turboshaft_branch_combine_test_branch_combine_uint32_and_less_than_or_equal_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_LESS_THAN_OR_EQUAL_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_LESS_THAN_OR_EQUAL_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineUint32AndLessThanOrEqualZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = RawMachineAssemblerTester::<i32>::uint32_greater_than(
            m,
            V::<Word32>::from_op_index(add),
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                0,
            ),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_GREATER_THAN_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_uint32_and_greater_than_zero_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_GREATER_THAN_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32AndGreaterThanZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 813)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 813), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 813), UniquePtrTurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest>::new_turboshaft_branch_combine_test_branch_combine_uint32_and_greater_than_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_GREATER_THAN_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_AND_GREATER_THAN_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineUint32AndGreaterThanZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = RawMachineAssemblerTester::<i32>::uint32_greater_than_or_equal(
            m,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                0,
            ),
            V::<Word32>::from_op_index(add),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_AND_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_uint32_zero_greater_than_or_equal_and_test_test_info()
{
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32ZeroGreaterThanOrEqualAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 840)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 840), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 840), UniquePtrTurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest>::new_turboshaft_branch_combine_test_branch_combine_uint32_zero_greater_than_or_equal_and_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_GREATER_THAN_OR_EQUAL_AND_TEST_VTABLE: rt::Const<
    (rt::VTable<TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineUint32ZeroGreaterThanOrEqualAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest {
    pub base: TestWithIsolateAndZone,
}

impl TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t_constant: i32 = -1033;
        let f_constant: i32 = 825118;
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_isolate(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Uint32(),
                MachineType::Uint32()
            )
        );
        let p0 = RawMachineAssemblerTester::<i32>::parameter(m, 0);
        let p1 = RawMachineAssemblerTester::<i32>::parameter(m, 1);
        let add = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_bitwise_and(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_op_index(p0),
            ConstOrV::<Word32, u32>::from_op_index(p1),
        )
        .base;
        let compare = AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::uint32_less_than(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                    &raw mut (*m).base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                    0,
                ),
            ),
            ConstOrV::<Word32, u32>::from_op_index(add),
        );
        let blocka = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        let blockb = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base_assembler);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::branch_word32(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            compare,
            blocka,
            blockb,
            BranchHint::None,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blocka);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                t_constant,
            )
            .base,
        );
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*m).base_assembler, blockb);
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::return_(
            &raw mut (*m).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
                &raw mut (*m).base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
                f_constant,
            )
            .base,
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

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_AND_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_branch_combine_test_branch_combine_uint32_zero_less_than_and_test_test_info() {
    *TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TurboshaftBranchCombineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchCombineUint32ZeroLessThanAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 866)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 866), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-branch-combine-unittest.cc".as_ptr(), 866), UniquePtrTurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest>, UniquePtrTurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest>(TestFactoryImpl::<TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest>::new_turboshaft_branch_combine_test_branch_combine_uint32_zero_less_than_and_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest),
    pub delete: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest),
    pub set_up: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest),
    pub tear_down: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest),
    pub test_body: unsafe fn(*mut TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest),
    pub setup: unsafe fn(
        *mut TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_BRANCH_COMBINE_TEST_BRANCH_COMBINE_UINT32_ZERO_LESS_THAN_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTestVtable {
        destroy: TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest::destroy,
        delete: |p0| unsafe {
            TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftBranchCombineTestBranchCombineUint32ZeroLessThanAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
