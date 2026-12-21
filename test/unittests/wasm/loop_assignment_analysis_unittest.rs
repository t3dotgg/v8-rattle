// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/loop-assignment-analysis-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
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
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_2, expect_false, expect_false_2,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTest {
    pub base: TestWithZone,
    pub sigs: TestSignatures,
    pub num_locals: u32,
}

rt::derives!(WasmLoopAssignmentAnalyzerTest, base: TestWithZone);

impl WasmLoopAssignmentAnalyzerTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_VTABLE));
        self.m().num_locals = 0;
    }

    #[inline]
    pub unsafe fn analyze(&self, start: Ptr<u8>, end: Ptr<u8>, loop_is_innermost: Ptr<bool>) -> Ptr<BitVector> {
        analyze_loop_assignment_for_testing(self.zone(), self.num_locals, start, end, loop_is_innermost)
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
        type_info: ptr::null(),
        slots: WasmLoopAssignmentAnalyzerTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoopAssignmentAnalyzerTestEmpty0Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestEmpty0Test, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestEmpty0Test {
    pub unsafe fn test_body(&self) {
        let mut code: [u8; 1] = [0];
        let assigned = self.analyze(code.p().cast(), code.p().cast(), Ptr::null());
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<BitVector>(c"assigned".p(), c"nullptr".p(), assigned.p(), Ptr::to(&mut Ptr::null())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(),
                    39,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Empty0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 36)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 36), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 36), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestEmpty0Test>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestEmpty0Test>::new_wasm_loop_assignment_analyzer_test_empty0_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestEmpty0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_EMPTY0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestEmpty0TestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestEmpty1Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestEmpty1Test, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestEmpty1Test {
    pub unsafe fn test_body(&self) {
        let mut code: [u8; 3] = [EXPR_LOOP as u8, VOID_CODE, 0];
        for _ in 0..5i32 {
            let assigned = self.analyze(code.p().cast(), code.p().cast::<u8>().add(arraysize!(code)), Ptr::null());
            let mut j: i32 = 0;
            while j < assigned.length() {
                {
                    expect_false_2!(
                        assigned.contains(j),
                        c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
                        c"assigned->Contains(j)",
                        47
                    );
                }
                j += 1;
            }
            self.m().num_locals = self.num_locals.wrapping_add(1);
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_EMPTY1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_empty1_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_EMPTY1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Empty1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 42)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 42), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 42), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestEmpty1Test>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestEmpty1Test>::new_wasm_loop_assignment_analyzer_test_empty1_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestEmpty1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_EMPTY1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestEmpty1TestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestOneTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestOneTest, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestOneTest {
    pub unsafe fn test_body(&self) {
        self.m().num_locals = 5;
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
            let assigned = self.analyze(code.p().cast(), code.p().cast::<u8>().add(arraysize!(code)), Ptr::null());
            let mut j: i32 = 0;
            while j < assigned.length() {
                {
                    expect_eq_2!(
                        Ptr::to(&mut (j == i)),
                        Ptr::to(&mut assigned.contains(j)),
                        bool,
                        bool,
                        c"j == i",
                        c"assigned->Contains(j)",
                        c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
                        59
                    );
                }
                j += 1;
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_one_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"One".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 53)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 53), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 53), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestOneTest>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestOneTest>::new_wasm_loop_assignment_analyzer_test_one_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestOneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestOneTestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestTeeOneTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestTeeOneTest, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestTeeOneTest {
    pub unsafe fn test_body(&self) {
        self.m().num_locals = 5;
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
            let assigned = self.analyze(code.p().cast(), code.p().cast::<u8>().add(arraysize!(code)), Ptr::null());
            let mut j: i32 = 0;
            while j < assigned.length() {
                {
                    expect_eq_2!(
                        Ptr::to(&mut (j == i)),
                        Ptr::to(&mut assigned.contains(j)),
                        bool,
                        bool,
                        c"j == i",
                        c"assigned->Contains(j)",
                        c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
                        70
                    );
                }
                j += 1;
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TEE_ONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_tee_one_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TEE_ONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TeeOne".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 64)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 64), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 64), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestTeeOneTest>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestTeeOneTest>::new_wasm_loop_assignment_analyzer_test_tee_one_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestTeeOneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TEE_ONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestTeeOneTestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestOneBeyondTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestOneBeyondTest, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestOneBeyondTest {
    pub unsafe fn test_body(&self) {
        self.m().num_locals = 5;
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
            let assigned = self.analyze(code.p().cast(), code.p().cast::<u8>().add(arraysize!(code)), Ptr::null());
            let mut j: i32 = 0;
            while j < assigned.length() {
                {
                    expect_eq_2!(
                        Ptr::to(&mut (j == i)),
                        Ptr::to(&mut assigned.contains(j)),
                        bool,
                        bool,
                        c"j == i",
                        c"assigned->Contains(j)",
                        c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
                        81
                    );
                }
                j += 1;
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_BEYOND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_one_beyond_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_BEYOND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneBeyond".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 75)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 75), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 75), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestOneBeyondTest>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestOneBeyondTest>::new_wasm_loop_assignment_analyzer_test_one_beyond_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestOneBeyondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_ONE_BEYOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestOneBeyondTestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestTwoTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestTwoTest, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestTwoTest {
    pub unsafe fn test_body(&self) {
        self.m().num_locals = 5;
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
                let assigned = self.analyze(code.p().cast(), code.p().cast::<u8>().add(arraysize!(code)), Ptr::null());
                let mut k: i32 = 0;
                while k < assigned.length() {
                    {
                        let expected = k == i || k == j;
                        expect_eq_2!(
                            expected.p(),
                            Ptr::to(&mut assigned.contains(k)),
                            bool,
                            bool,
                            c"expected",
                            c"assigned->Contains(k)",
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
                            94
                        );
                    }
                    k += 1;
                }
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TWO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_two_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TWO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Two".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 86)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 86), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 86), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestTwoTest>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestTwoTest>::new_wasm_loop_assignment_analyzer_test_two_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestTwoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_TWO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestTwoTestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestNestedIfTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestNestedIfTest, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestNestedIfTest {
    pub unsafe fn test_body(&self) {
        self.m().num_locals = 5;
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
            let assigned = self.analyze(code.p().cast(), code.p().cast::<u8>().add(arraysize!(code)), Ptr::null());
            let mut j: i32 = 0;
            while j < assigned.length() {
                {
                    let expected = i == j || j == 0 || j == 1;
                    expect_eq_2!(
                        expected.p(),
                        Ptr::to(&mut assigned.contains(j)),
                        bool,
                        bool,
                        c"expected",
                        c"assigned->Contains(j)",
                        c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
                        108
                    );
                }
                j += 1;
            }
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_IF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_nested_if_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_IF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedIf".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 100)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 100), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 100), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestNestedIfTest>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestNestedIfTest>::new_wasm_loop_assignment_analyzer_test_nested_if_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestNestedIfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_IF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestNestedIfTestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestBigLocalTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestBigLocalTest, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestBigLocalTest {
    pub unsafe fn test_body(&self) {
        self.m().num_locals = 65000;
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
                let assigned = self.analyze(code.p().cast(), code.p().cast::<u8>().add(arraysize!(code)), Ptr::null());
                let mut j: i32 = 0;
                while j < assigned.length() {
                    {
                        let expected = i == j;
                        expect_eq_2!(
                            expected.p(),
                            Ptr::to(&mut assigned.contains(j)),
                            bool,
                            bool,
                            c"expected",
                            c"assigned->Contains(j)",
                            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
                            121
                        );
                    }
                    j += 1;
                }
            }
            i = rt::f64_to_i32(i as f64 * 1.5);
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BIG_LOCAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_big_local_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BIG_LOCAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BigLocal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 113)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 113), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 113), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestBigLocalTest>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestBigLocalTest>::new_wasm_loop_assignment_analyzer_test_big_local_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestBigLocalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BIG_LOCAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestBigLocalTestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestBreakTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestBreakTest, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestBreakTest {
    pub unsafe fn test_body(&self) {
        self.m().num_locals = 3;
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
        let assigned = self.analyze(code.p().cast(), code.p().cast::<u8>().add(arraysize!(code)), Ptr::null());
        let mut j: i32 = 0;
        while j < assigned.length() {
            {
                let expected = j == 1;
                expect_eq_2!(
                    expected.p(),
                    Ptr::to(&mut assigned.contains(j)),
                    bool,
                    bool,
                    c"expected",
                    c"assigned->Contains(j)",
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
                    135
                );
            }
            j += 1;
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BREAK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_break_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BREAK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Break".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 126)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 126), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 126), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestBreakTest>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestBreakTest>::new_wasm_loop_assignment_analyzer_test_break_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestBreakTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_BREAK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestBreakTestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestLoop1Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestLoop1Test, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestLoop1Test {
    pub unsafe fn test_body(&self) {
        self.m().num_locals = 5;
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
        let assigned = self.analyze(code.p().cast(), code.p().cast::<u8>().add(arraysize!(code)), Ptr::null());
        let mut j: i32 = 0;
        while j < assigned.length() {
            {
                let expected = j == 3;
                expect_eq_2!(
                    expected.p(),
                    Ptr::to(&mut assigned.contains(j)),
                    bool,
                    bool,
                    c"expected",
                    c"assigned->Contains(j)",
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
                    151
                );
            }
            j += 1;
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_loop1_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Loop1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 139)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 139), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 139), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestLoop1Test>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestLoop1Test>::new_wasm_loop_assignment_analyzer_test_loop1_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestLoop1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestLoop1TestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestLoop2Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestLoop2Test, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestLoop2Test {
    pub unsafe fn test_body(&self) {
        self.m().num_locals = 6;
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
        let assigned =
            self.analyze(code.p().cast::<u8>().add(2), code.p().cast::<u8>().add(arraysize!(code)), Ptr::null());
        let mut j: i32 = 0;
        while j < assigned.length() {
            {
                let expected = j == iter as i32 || j == sum as i32;
                expect_eq_2!(
                    expected.p(),
                    Ptr::to(&mut assigned.contains(j)),
                    bool,
                    bool,
                    c"expected",
                    c"assigned->Contains(j)",
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
                    176
                );
            }
            j += 1;
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_loop2_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Loop2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 155)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 155), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 155), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestLoop2Test>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestLoop2Test>::new_wasm_loop_assignment_analyzer_test_loop2_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestLoop2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_LOOP2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestLoop2TestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestNestedLoopTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestNestedLoopTest, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestNestedLoopTest {
    pub unsafe fn test_body(&self) {
        self.m().num_locals = 5;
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
        let outer_assigned =
            self.analyze(code.p().cast(), code.p().cast::<u8>().add(arraysize!(code)), outer_is_innermost.p());
        let mut j: i32 = 0;
        while j < outer_assigned.length() {
            {
                let expected = j == 0;
                expect_eq_2!(
                    expected.p(),
                    Ptr::to(&mut outer_assigned.contains(j)),
                    bool,
                    bool,
                    c"expected",
                    c"outer_assigned->Contains(j)",
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
                    189
                );
            }
            j += 1;
        }
        expect_false!(
            outer_is_innermost,
            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
            c"outer_is_innermost",
            191
        );
        let mut inner_is_innermost = false;
        let inner_assigned = self.analyze(
            code.p().cast::<u8>().add(2),
            code.p().cast::<u8>().add(arraysize!(code)),
            inner_is_innermost.p(),
        );
        let mut j: i32 = 0;
        while j < inner_assigned.length() {
            {
                let expected = j == 0;
                expect_eq_2!(
                    expected.p(),
                    Ptr::to(&mut inner_assigned.contains(j)),
                    bool,
                    bool,
                    c"expected",
                    c"inner_assigned->Contains(j)",
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
                    198
                );
            }
            j += 1;
        }
        expect_true_2!(
            inner_is_innermost,
            c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc",
            c"inner_is_innermost",
            200
        );
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_nested_loop_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 180)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 180), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 180), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestNestedLoopTest>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestNestedLoopTest>::new_wasm_loop_assignment_analyzer_test_nested_loop_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestNestedLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_NESTED_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestNestedLoopTestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestMalformedTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestMalformedTest, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestMalformedTest {
    pub unsafe fn test_body(&self) {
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
        let assigned = self.analyze(code.p().cast(), code.p().cast::<u8>().add(arraysize!(code)), Ptr::null());
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<BitVector>(c"assigned".p(), c"nullptr".p(), assigned.p(), Ptr::to(&mut Ptr::null())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(),
                    208,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_MALFORMED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_malformed_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_MALFORMED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Malformed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 203)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 203), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 203), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestMalformedTest>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestMalformedTest>::new_wasm_loop_assignment_analyzer_test_malformed_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestMalformedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_MALFORMED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestMalformedTestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest {
    pub unsafe fn test_body(&self) {
        let mut code: [u8; 4] = [EXPR_LOOP as u8, VOID_CODE, 0xFF, EXPR_END as u8];
        let assigned = self.analyze(code.p().cast(), code.p().cast::<u8>().add(arraysize!(code)), Ptr::null());
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<BitVector>(c"assigned".p(), c"nullptr".p(), assigned.p(), Ptr::to(&mut Ptr::null())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(),
                    214,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_INVALID_OPCODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_invalid_opcode_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_INVALID_OPCODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidOpcode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 211)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 211), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 211), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestInvalidOpcodeTest>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest>::new_wasm_loop_assignment_analyzer_test_invalid_opcode_test())).0).release().cast())
    };
}

impl WasmLoopAssignmentAnalyzerTestInvalidOpcodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_INVALID_OPCODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestInvalidOpcodeTestVtable {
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
pub struct WasmLoopAssignmentAnalyzerTestRegress642867Test {
    pub base: WasmLoopAssignmentAnalyzerTest,
}

rt::derives!(WasmLoopAssignmentAnalyzerTestRegress642867Test, base: WasmLoopAssignmentAnalyzerTest);

impl WasmLoopAssignmentAnalyzerTestRegress642867Test {
    pub unsafe fn test_body(&self) {
        if TEST_BODY_CODE_GUARD.begin() {
            *TEST_BODY_CODE.start().m() = [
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
        self.analyze(
            TEST_BODY_CODE.p().cast(),
            TEST_BODY_CODE.p().cast::<u8>().add(rt::len(TEST_BODY_CODE.p())),
            Ptr::null(),
        );
    }
}

pub static WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_REGRESS_642867_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_loop_assignment_analyzer_test_regress_642867_test_test_info() {
    *WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_REGRESS_642867_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmLoopAssignmentAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), c"regress_642867".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 217)).0), get_type_id_wasm_loop_assignment_analyzer_test(), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 217), SuiteApiResolver::<WasmLoopAssignmentAnalyzerTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/loop-assignment-analysis-unittest.cc".p(), 217), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmLoopAssignmentAnalyzerTestRegress642867Test>(TestFactoryImpl::<WasmLoopAssignmentAnalyzerTestRegress642867Test>::new_wasm_loop_assignment_analyzer_test_regress_642867_test())).0).release().cast())
    };
}

/// local index LEB128 0xFFFFFFFA
pub static TEST_BODY_CODE: rt::Late<[u8; 11]> = rt::Late::zeroed();

pub static TEST_BODY_CODE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl WasmLoopAssignmentAnalyzerTestRegress642867Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmLoopAssignmentAnalyzerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_LOOP_ASSIGNMENT_ANALYZER_TEST_REGRESS642867_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmLoopAssignmentAnalyzerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmLoopAssignmentAnalyzerTestRegress642867TestVtable {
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
