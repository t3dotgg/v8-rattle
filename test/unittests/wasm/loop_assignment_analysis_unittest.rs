// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/loop-assignment-analysis-unittest.cc

use crate::lib::memory::{
    UniquePtrWasmLoopAssignmentAnalyzerTestBigLocalTest, UniquePtrWasmLoopAssignmentAnalyzerTestBreakTest,
    UniquePtrWasmLoopAssignmentAnalyzerTestEmpty0Test, UniquePtrWasmLoopAssignmentAnalyzerTestEmpty1Test,
    UniquePtrWasmLoopAssignmentAnalyzerTestInvalidOpcodeTest, UniquePtrWasmLoopAssignmentAnalyzerTestLoop1Test,
    UniquePtrWasmLoopAssignmentAnalyzerTestLoop2Test, UniquePtrWasmLoopAssignmentAnalyzerTestMalformedTest,
    UniquePtrWasmLoopAssignmentAnalyzerTestNestedIfTest, UniquePtrWasmLoopAssignmentAnalyzerTestNestedLoopTest,
    UniquePtrWasmLoopAssignmentAnalyzerTestOneBeyondTest, UniquePtrWasmLoopAssignmentAnalyzerTestOneTest,
    UniquePtrWasmLoopAssignmentAnalyzerTestRegress642867Test, UniquePtrWasmLoopAssignmentAnalyzerTestTeeOneTest,
    UniquePtrWasmLoopAssignmentAnalyzerTestTwoTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::MachineType;
use crate::src::utils::bit_vector::BitVector;
use crate::src::wasm::function_body_decoder::analyze_loop_assignment_for_testing;
use crate::src::wasm::wasm_constants::VOID_CODE;
use crate::src::wasm::wasm_opcodes::{
    EXPR_BLOCK, EXPR_BR, EXPR_BR_TABLE, EXPR_ELSE, EXPR_END, EXPR_F32_ADD, EXPR_F32_NEG, EXPR_I32_CONST, EXPR_I32_SUB,
    EXPR_IF, EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOCAL_TEE, EXPR_LOOP,
};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::load_store_opcode_of;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_loop_assignment_analyzer_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
    pub sigs: TestSignatures,
    pub num_locals: u32,
}

impl WasmLoopAssignmentAnalyzerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).num_locals = 0;
    }

    #[inline]
    pub unsafe fn analyze(
        this: *mut Self,
        start: *const u8,
        end: *const u8,
        loop_is_innermost: *mut bool,
    ) -> *mut BitVector {
        analyze_loop_assignment_for_testing(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            (*this).num_locals,
            start,
            end,
            loop_is_innermost,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_VTABLE: rt::Const<(rt::VTable<WasmLoopAssignmentAnalyzerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmLoopAssignmentAnalyzerTestVtable {
            destroy: WasmLoopAssignmentAnalyzerTest::destroy,
            delete: |p0| unsafe {
                WasmLoopAssignmentAnalyzerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestEmpty0Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestEmpty0Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code: [u8; 1] = [0];
        let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            &raw mut code as *const u8,
            &raw mut code as *const u8,
            std::ptr::null_mut::<bool>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<BitVector>(
                &raw mut gtest_ar,
                c"assigned".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const assigned,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestEmpty0Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Empty0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    36,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                36,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                36,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestEmpty0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestEmpty0Test>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestEmpty0Test>::new_wasm_loop_assignment_analyzer_test_empty0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestEmpty0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_EMPTY0_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestEmpty0TestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestEmpty0Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestEmpty0Test),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestEmpty0Test),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestEmpty0Test),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestEmpty0Test),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestEmpty0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_EMPTY0_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestEmpty0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestEmpty0TestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestEmpty0Test::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestEmpty0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestEmpty0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestEmpty1Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestEmpty1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code: [u8; 3] = [EXPR_LOOP as u8, VOID_CODE, 0];
        for _ in 0..5i32 {
            let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
                this as *mut WasmLoopAssignmentAnalyzerTest,
                &raw mut code as *const u8,
                (&raw mut code as *mut u8).add(arraysize!(code)),
                std::ptr::null_mut::<bool>(),
            );
            let mut j: i32 = 0;
            while j < BitVector::length(assigned) {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BitVector::contains(assigned, j)),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                    __size: 62,
                                    _of: std::marker::PhantomData,
                                },
                                47,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"assigned->Contains(j)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                j += 1;
            }
            (*this).base.num_locals = (*this).base.num_locals.wrapping_add(1);
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_EMPTY1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_empty1_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_EMPTY1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestEmpty1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Empty1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                42,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestEmpty1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestEmpty1Test>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestEmpty1Test>::new_wasm_loop_assignment_analyzer_test_empty1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestEmpty1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_EMPTY1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestEmpty1TestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestEmpty1Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestEmpty1Test),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestEmpty1Test),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestEmpty1Test),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestEmpty1Test),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestEmpty1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_EMPTY1_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestEmpty1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestEmpty1TestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestEmpty1Test::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestEmpty1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestEmpty1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestOneTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestOneTest {
    pub unsafe fn test_body(this: *mut Self) {
        (*this).base.num_locals = 5;
        for i in 0..5i32 {
            let mut code: [u8; 7] = [
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_SET as u8,
                i as u8,
                EXPR_END as u8,
            ];
            let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
                this as *mut WasmLoopAssignmentAnalyzerTest,
                &raw mut code as *const u8,
                (&raw mut code as *mut u8).add(arraysize!(code)),
                std::ptr::null_mut::<bool>(),
            );
            let mut j: i32 = 0;
            while j < BitVector::length(assigned) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<bool, bool>(
                        &raw mut gtest_ar,
                        c"j == i".as_ptr(),
                        c"assigned->Contains(j)".as_ptr(),
                        &(j == i),
                        &BitVector::contains(assigned, j),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                59,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                j += 1;
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_one_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestOneTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    53,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                53,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                53,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestOneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestOneTest>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestOneTest>::new_wasm_loop_assignment_analyzer_test_one_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestOneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestOneTestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestOneTest),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestOneTest),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestOneTest),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestOneTest),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestOneTest),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestOneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestOneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestOneTestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestOneTest::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestOneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestOneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestTeeOneTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestTeeOneTest {
    pub unsafe fn test_body(this: *mut Self) {
        (*this).base.num_locals = 5;
        for i in 0..5i32 {
            let mut code: [u8; 7] = [
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_TEE as u8,
                i as u8,
                EXPR_END as u8,
            ];
            let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
                this as *mut WasmLoopAssignmentAnalyzerTest,
                &raw mut code as *const u8,
                (&raw mut code as *mut u8).add(arraysize!(code)),
                std::ptr::null_mut::<bool>(),
            );
            let mut j: i32 = 0;
            while j < BitVector::length(assigned) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<bool, bool>(
                        &raw mut gtest_ar,
                        c"j == i".as_ptr(),
                        c"assigned->Contains(j)".as_ptr(),
                        &(j == i),
                        &BitVector::contains(assigned, j),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                70,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                j += 1;
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TEE_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_tee_one_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TEE_ONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestTeeOneTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TeeOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                64,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestTeeOneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestTeeOneTest>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestTeeOneTest>::new_wasm_loop_assignment_analyzer_test_tee_one_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestTeeOneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TEE_ONE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestTeeOneTestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestTeeOneTest),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestTeeOneTest),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestTeeOneTest),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestTeeOneTest),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestTeeOneTest),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestTeeOneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TEE_ONE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestTeeOneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestTeeOneTestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestTeeOneTest::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestTeeOneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestTeeOneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestOneBeyondTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestOneBeyondTest {
    pub unsafe fn test_body(this: *mut Self) {
        (*this).base.num_locals = 5;
        for i in 0..5i32 {
            let mut code: [u8; 11] = [
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_SET as u8,
                i as u8,
                EXPR_END as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_SET as u8,
                1,
            ];
            let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
                this as *mut WasmLoopAssignmentAnalyzerTest,
                &raw mut code as *const u8,
                (&raw mut code as *mut u8).add(arraysize!(code)),
                std::ptr::null_mut::<bool>(),
            );
            let mut j: i32 = 0;
            while j < BitVector::length(assigned) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<bool, bool>(
                        &raw mut gtest_ar,
                        c"j == i".as_ptr(),
                        c"assigned->Contains(j)".as_ptr(),
                        &(j == i),
                        &BitVector::contains(assigned, j),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                81,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                j += 1;
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_BEYOND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_one_beyond_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_BEYOND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestOneBeyondTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"OneBeyond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    75,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                75,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                75,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestOneBeyondTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestOneBeyondTest>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestOneBeyondTest>::new_wasm_loop_assignment_analyzer_test_one_beyond_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestOneBeyondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_BEYOND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestOneBeyondTestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestOneBeyondTest),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestOneBeyondTest),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestOneBeyondTest),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestOneBeyondTest),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestOneBeyondTest),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestOneBeyondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_BEYOND_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestOneBeyondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestOneBeyondTestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestOneBeyondTest::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestOneBeyondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestOneBeyondTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestTwoTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestTwoTest {
    pub unsafe fn test_body(this: *mut Self) {
        (*this).base.num_locals = 5;
        for i in 0..5i32 {
            for j in 0..5i32 {
                let mut code: [u8; 11] = [
                    EXPR_LOOP as u8,
                    VOID_CODE,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_SET as u8,
                    i as u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_SET as u8,
                    j as u8,
                    EXPR_END as u8,
                ];
                let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
                    this as *mut WasmLoopAssignmentAnalyzerTest,
                    &raw mut code as *const u8,
                    (&raw mut code as *mut u8).add(arraysize!(code)),
                    std::ptr::null_mut::<bool>(),
                );
                let mut k: i32 = 0;
                while k < BitVector::length(assigned) {
                    let expected = k == i || k == j;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<bool, bool>(
                            &raw mut gtest_ar,
                            c"expected".as_ptr(),
                            c"assigned->Contains(k)".as_ptr(),
                            &raw const expected,
                            &BitVector::contains(assigned, k),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                    94,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    k += 1;
                }
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TWO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_two_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TWO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestTwoTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Two".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    86,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                86,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestTwoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestTwoTest>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestTwoTest>::new_wasm_loop_assignment_analyzer_test_two_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestTwoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TWO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestTwoTestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestTwoTest),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestTwoTest),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestTwoTest),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestTwoTest),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestTwoTest),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestTwoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TWO_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestTwoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestTwoTestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestTwoTest::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestTwoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestTwoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestNestedIfTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestNestedIfTest {
    pub unsafe fn test_body(this: *mut Self) {
        (*this).base.num_locals = 5;
        for i in 0..5i32 {
            let mut code: [u8; 19] = [
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_SET as u8,
                0,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_SET as u8,
                i as u8,
                EXPR_ELSE as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_SET as u8,
                1,
                EXPR_END as u8,
                EXPR_END as u8,
            ];
            let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
                this as *mut WasmLoopAssignmentAnalyzerTest,
                &raw mut code as *const u8,
                (&raw mut code as *mut u8).add(arraysize!(code)),
                std::ptr::null_mut::<bool>(),
            );
            let mut j: i32 = 0;
            while j < BitVector::length(assigned) {
                let expected = i == j || j == 0 || j == 1;
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<bool, bool>(
                        &raw mut gtest_ar,
                        c"expected".as_ptr(),
                        c"assigned->Contains(j)".as_ptr(),
                        &raw const expected,
                        &BitVector::contains(assigned, j),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                108,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                j += 1;
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_IF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_nested_if_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_IF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestNestedIfTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"NestedIf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                100,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestNestedIfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestNestedIfTest>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestNestedIfTest>::new_wasm_loop_assignment_analyzer_test_nested_if_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestNestedIfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_IF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestNestedIfTestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestNestedIfTest),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestNestedIfTest),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestNestedIfTest),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestNestedIfTest),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestNestedIfTest),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestNestedIfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_IF_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestNestedIfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestNestedIfTestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestNestedIfTest::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestNestedIfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestNestedIfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestBigLocalTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestBigLocalTest {
    pub unsafe fn test_body(this: *mut Self) {
        (*this).base.num_locals = 65000;
        let mut i: i32 = 13;
        while i < 65000 {
            {
                let mut code: [u8; 9] = [
                    EXPR_LOOP as u8,
                    VOID_CODE,
                    EXPR_I32_CONST as u8,
                    11 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_SET as u8,
                    ((i & ((1 << 7) - 1)) | 0x80) as u8,
                    (((i >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((i >> 14) & ((1 << 7) - 1)) as u8,
                    EXPR_END as u8,
                ];
                let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
                    this as *mut WasmLoopAssignmentAnalyzerTest,
                    &raw mut code as *const u8,
                    (&raw mut code as *mut u8).add(arraysize!(code)),
                    std::ptr::null_mut::<bool>(),
                );
                let mut j: i32 = 0;
                while j < BitVector::length(assigned) {
                    let expected = i == j;
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<bool, bool>(
                            &raw mut gtest_ar,
                            c"expected".as_ptr(),
                            c"assigned->Contains(j)".as_ptr(),
                            &raw const expected,
                            &BitVector::contains(assigned, j),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                                    121,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    j += 1;
                }
            }
            i = rt::f64_to_i32(i as f64 * 1.5);
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BIG_LOCAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_big_local_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BIG_LOCAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestBigLocalTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BigLocal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                113,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestBigLocalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestBigLocalTest>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestBigLocalTest>::new_wasm_loop_assignment_analyzer_test_big_local_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestBigLocalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BIG_LOCAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestBigLocalTestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestBigLocalTest),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestBigLocalTest),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestBigLocalTest),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestBigLocalTest),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestBigLocalTest),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestBigLocalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BIG_LOCAL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestBigLocalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestBigLocalTestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestBigLocalTest::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestBigLocalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestBigLocalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestBreakTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestBreakTest {
    pub unsafe fn test_body(this: *mut Self) {
        (*this).base.num_locals = 3;
        let mut code: [u8; 18] = [
            EXPR_LOOP as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_IF as u8,
            VOID_CODE,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_SET as u8,
            1,
            EXPR_BR as u8,
            1,
            EXPR_END as u8,
            EXPR_END as u8,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_SET as u8,
            0,
        ];
        let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            &raw mut code as *const u8,
            (&raw mut code as *mut u8).add(arraysize!(code)),
            std::ptr::null_mut::<bool>(),
        );
        let mut j: i32 = 0;
        while j < BitVector::length(assigned) {
            let expected = j == 1;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"assigned->Contains(j)".as_ptr(),
                    &raw const expected,
                    &BitVector::contains(assigned, j),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            135,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            j += 1;
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BREAK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_break_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BREAK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestBreakTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Break".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                126,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestBreakTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestBreakTest>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestBreakTest>::new_wasm_loop_assignment_analyzer_test_break_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestBreakTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BREAK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestBreakTestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestBreakTest),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestBreakTest),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestBreakTest),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestBreakTest),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestBreakTest),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestBreakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BREAK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestBreakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestBreakTestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestBreakTest::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestBreakTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestBreakTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestLoop1Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestLoop1Test {
    pub unsafe fn test_body(this: *mut Self) {
        (*this).base.num_locals = 5;
        let mut code: [u8; 19] = [
            EXPR_LOOP as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_IF as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_SUB as u8,
            EXPR_LOCAL_SET as u8,
            3,
            EXPR_BR as u8,
            0,
            EXPR_END as u8,
            EXPR_END as u8,
            EXPR_LOCAL_GET as u8,
            0,
        ];
        let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            &raw mut code as *const u8,
            (&raw mut code as *mut u8).add(arraysize!(code)),
            std::ptr::null_mut::<bool>(),
        );
        let mut j: i32 = 0;
        while j < BitVector::length(assigned) {
            let expected = j == 3;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"assigned->Contains(j)".as_ptr(),
                    &raw const expected,
                    &BitVector::contains(assigned, j),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            151,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            j += 1;
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_loop1_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestLoop1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Loop1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                139,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestLoop1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestLoop1Test>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestLoop1Test>::new_wasm_loop_assignment_analyzer_test_loop1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestLoop1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestLoop1TestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestLoop1Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestLoop1Test),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestLoop1Test),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestLoop1Test),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestLoop1Test),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestLoop1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP1_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestLoop1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestLoop1TestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestLoop1Test::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestLoop1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestLoop1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestLoop2Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestLoop2Test {
    pub unsafe fn test_body(this: *mut Self) {
        (*this).base.num_locals = 6;
        let iter: u8 = 0;
        let sum: u8 = 3;
        let mut code: [u8; 42] = [
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_LOOP as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            iter,
            EXPR_IF as u8,
            VOID_CODE,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            sum,
            EXPR_LOCAL_GET as u8,
            iter,
            load_store_opcode_of(MachineType::Float32(), false) as u8,
            0,
            0,
            EXPR_F32_ADD as u8,
            EXPR_LOCAL_SET as u8,
            sum,
            EXPR_LOCAL_GET as u8,
            iter,
            EXPR_I32_CONST as u8,
            4 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_SUB as u8,
            EXPR_LOCAL_SET as u8,
            iter,
            EXPR_END as u8,
            EXPR_BR as u8,
            1,
            EXPR_END as u8,
            EXPR_END as u8,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            sum,
            load_store_opcode_of(MachineType::Float32(), true) as u8,
            0,
            0,
            EXPR_LOCAL_GET as u8,
            iter,
            EXPR_END as u8,
        ];
        let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            (&raw mut code as *mut u8).add(2),
            (&raw mut code as *mut u8).add(arraysize!(code)),
            std::ptr::null_mut::<bool>(),
        );
        let mut j: i32 = 0;
        while j < BitVector::length(assigned) {
            let expected = j == iter as i32 || j == sum as i32;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"assigned->Contains(j)".as_ptr(),
                    &raw const expected,
                    &BitVector::contains(assigned, j),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            176,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            j += 1;
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_loop2_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestLoop2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Loop2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestLoop2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestLoop2Test>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestLoop2Test>::new_wasm_loop_assignment_analyzer_test_loop2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestLoop2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestLoop2TestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestLoop2Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestLoop2Test),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestLoop2Test),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestLoop2Test),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestLoop2Test),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestLoop2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP2_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestLoop2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestLoop2TestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestLoop2Test::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestLoop2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestLoop2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestNestedLoopTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestNestedLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        (*this).base.num_locals = 5;
        let mut code: [u8; 9] = [
            EXPR_LOOP as u8,
            VOID_CODE,
            EXPR_LOOP as u8,
            VOID_CODE,
            1,
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_END as u8,
            EXPR_END as u8,
        ];
        let mut outer_is_innermost = false;
        let outer_assigned = WasmLoopAssignmentAnalyzerTest::analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            &raw mut code as *const u8,
            (&raw mut code as *mut u8).add(arraysize!(code)),
            &raw mut outer_is_innermost,
        );
        let mut j: i32 = 0;
        while j < BitVector::length(outer_assigned) {
            let expected = j == 0;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"outer_assigned->Contains(j)".as_ptr(),
                    &raw const expected,
                    &BitVector::contains(outer_assigned, j),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            189,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            j += 1;
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(outer_is_innermost),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        191,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"outer_is_innermost".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mut inner_is_innermost = false;
        let inner_assigned = WasmLoopAssignmentAnalyzerTest::analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            (&raw mut code as *mut u8).add(2),
            (&raw mut code as *mut u8).add(arraysize!(code)),
            &raw mut inner_is_innermost,
        );
        let mut j: i32 = 0;
        while j < BitVector::length(inner_assigned) {
            let expected = j == 0;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"inner_assigned->Contains(j)".as_ptr(),
                    &raw const expected,
                    &BitVector::contains(inner_assigned, j),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            198,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            j += 1;
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(inner_is_innermost),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        200,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inner_is_innermost".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_nested_loop_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestNestedLoopTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"NestedLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    180,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                180,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestNestedLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestNestedLoopTest>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestNestedLoopTest>::new_wasm_loop_assignment_analyzer_test_nested_loop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestNestedLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestNestedLoopTestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestNestedLoopTest),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestNestedLoopTest),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestNestedLoopTest),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestNestedLoopTest),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestNestedLoopTest),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestNestedLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestNestedLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestNestedLoopTestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestNestedLoopTest::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestNestedLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestNestedLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestMalformedTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestMalformedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code: [u8; 18] = [
            EXPR_LOOP as u8,
            VOID_CODE,
            EXPR_F32_NEG as u8,
            EXPR_BR_TABLE as u8,
            0x0E,
            b'h',
            b'e',
            b'l',
            b'l',
            b'o',
            b',',
            b' ',
            b'w',
            b'o',
            b'r',
            b'l',
            b'd',
            b'!',
        ];
        let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            &raw mut code as *const u8,
            (&raw mut code as *mut u8).add(arraysize!(code)),
            std::ptr::null_mut::<bool>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<BitVector>(
                &raw mut gtest_ar,
                c"assigned".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const assigned,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_MALFORMED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_malformed_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_MALFORMED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestMalformedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Malformed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    203,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                203,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestMalformedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestMalformedTest>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestMalformedTest>::new_wasm_loop_assignment_analyzer_test_malformed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestMalformedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_MALFORMED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestMalformedTestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestMalformedTest),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestMalformedTest),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestMalformedTest),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestMalformedTest),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestMalformedTest),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestMalformedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_MALFORMED_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestMalformedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestMalformedTestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestMalformedTest::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestMalformedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestMalformedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code: [u8; 4] = [EXPR_LOOP as u8, VOID_CODE, 0xFF, EXPR_END as u8];
        let assigned = WasmLoopAssignmentAnalyzerTest::analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            &raw mut code as *const u8,
            (&raw mut code as *mut u8).add(arraysize!(code)),
            std::ptr::null_mut::<bool>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<BitVector>(
                &raw mut gtest_ar,
                c"assigned".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const assigned,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_INVALID_OPCODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_invalid_opcode_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_INVALID_OPCODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestInvalidOpcodeTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"InvalidOpcode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                211,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestInvalidOpcodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest>::new_wasm_loop_assignment_analyzer_test_invalid_opcode_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_INVALID_OPCODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestInvalidOpcodeTestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_INVALID_OPCODE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestInvalidOpcodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestInvalidOpcodeTestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestRegress642867Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

impl WasmLoopAssignmentAnalyzerTestRegress642867Test {
    pub unsafe fn test_body(this: *mut Self) {
        if TEST_BODY_CODE_GUARD.begin() {
            *TEST_BODY_CODE.start() = [
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_SET as u8,
                0xFA,
                0xFF,
                0xFF,
                0xFF,
                0x0F,
                EXPR_END as u8,
            ];
            TEST_BODY_CODE_GUARD.end();
        } // local index LEB128 0xFFFFFFFA
        // Just make sure that the analysis does not crash.
        WasmLoopAssignmentAnalyzerTest::analyze(
            this as *mut WasmLoopAssignmentAnalyzerTest,
            TEST_BODY_CODE.p() as *const u8,
            (TEST_BODY_CODE.p() as *const u8).add(rt::len(TEST_BODY_CODE.p())),
            std::ptr::null_mut::<bool>(),
        );
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_REGRESS_642867_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_regress_642867_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_REGRESS_642867_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmLoopAssignmentAnalyzerTestRegress642867Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmLoopAssignmentAnalyzerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"regress_642867".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            get_type_id_wasm_loop_assignment_analyzer_test(),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".as_ptr(),
                217,
            ),
            UniquePtrWasmLoopAssignmentAnalyzerTestRegress642867Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmLoopAssignmentAnalyzerTestRegress642867Test>>(TestFactoryImplVtable::<WasmLoopAssignmentAnalyzerTestRegress642867Test>::new_wasm_loop_assignment_analyzer_test_regress_642867_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// local index LEB128 0xFFFFFFFA
pub static TEST_BODY_CODE: rt::Late<[u8; 11]> = rt::Late::zeroed();

pub static TEST_BODY_CODE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl WasmLoopAssignmentAnalyzerTestRegress642867Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::construct(this as *mut WasmLoopAssignmentAnalyzerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_REGRESS642867_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmLoopAssignmentAnalyzerTest::destroy(this as *mut WasmLoopAssignmentAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestRegress642867TestVtable {
    pub destroy: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestRegress642867Test),
    pub delete: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestRegress642867Test),
    pub set_up: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestRegress642867Test),
    pub tear_down: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestRegress642867Test),
    pub test_body: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestRegress642867Test),
    pub setup: unsafe fn(*mut WasmLoopAssignmentAnalyzerTestRegress642867Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_REGRESS642867_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmLoopAssignmentAnalyzerTestRegress642867TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestRegress642867TestVtable {
        destroy: WasmLoopAssignmentAnalyzerTestRegress642867Test::destroy,
        delete: |p0| unsafe {
            WasmLoopAssignmentAnalyzerTestRegress642867Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmLoopAssignmentAnalyzerTestRegress642867Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
