// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/schedule-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrBasicBlockTestConstructorTest, UniquePtrBasicBlockTestGetCommonDominator1Test,
    UniquePtrBasicBlockTestGetCommonDominator2Test, UniquePtrBasicBlockTestGetCommonDominator3Test,
    UniquePtrScheduleTestAddBranchTest, UniquePtrScheduleTestAddCallTest, UniquePtrScheduleTestAddGotoTest,
    UniquePtrScheduleTestAddNodeTest, UniquePtrScheduleTestAddReturnTest, UniquePtrScheduleTestConstructorTest,
    UniquePtrScheduleTestInsertBranchTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::tuple::{tuple_1, tuple_2};
use crate::src::base::flags::Flags;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::schedule::{BasicBlock, BasicBlockId, Schedule};
use crate::src::zone::zone_containers::BasicBlockVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_schedule_test, get_type_id_test_with_isolate_and_zone,
};
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone, TestWithZone};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_with_2_matchers, elements_are_with_matcher, expect_that_2, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_6,
    expect_false, expect_gt, expect_ne_2, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTestConstructorTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BasicBlockTestConstructorTest, base: TestWithIsolateAndZone);

impl BasicBlockTestConstructorTest {
    pub unsafe fn test_body(&self) {
        let id = InternalTestWithIsolate::random_number_generator(self).next_int();
        rt::local!(b = BasicBlock::construct(self.zone(), BasicBlockId::from_int(id)));
        expect_false!(b.deferred(), c"../../test/unittests/compiler/schedule-unittest.cc", c"b.deferred()", 23);
        expect_gt!(
            Ptr::to(&mut 0),
            Ptr::to(&mut b.dominator_depth()),
            c"0",
            c"b.dominator_depth()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            24
        );
        expect_eq_6!(
            Ptr::null(),
            b.dominator(),
            BasicBlock,
            c"b.dominator()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            25
        );
        expect_eq_6!(
            Ptr::null(),
            b.rpo_next(),
            BasicBlock,
            c"b.rpo_next()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            26
        );
        expect_eq_2!(
            id.p(),
            Ptr::to(&mut b.id().to_int()),
            i32,
            i32,
            c"id",
            c"b.id().ToInt()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            27
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BasicBlockTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Constructor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    20,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                20,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                20,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBasicBlockTestConstructorTest>(
                    TestFactoryImpl::<BasicBlockTestConstructorTest>::new_basic_block_test_constructor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BasicBlockTestConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BASIC_BLOCK_TEST_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTestConstructorTestVtable {
    pub destroy: unsafe fn(*mut BasicBlockTestConstructorTest),
    pub delete: unsafe fn(*mut BasicBlockTestConstructorTest),
    pub set_up: unsafe fn(*mut BasicBlockTestConstructorTest),
    pub tear_down: unsafe fn(*mut BasicBlockTestConstructorTest),
    pub test_body: unsafe fn(*mut BasicBlockTestConstructorTest),
    pub setup: unsafe fn(*mut BasicBlockTestConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_BLOCK_TEST_CONSTRUCTOR_TEST_VTABLE: rt::Const<(rt::VTable<BasicBlockTestConstructorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BasicBlockTestConstructorTestVtable {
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
pub struct BasicBlockTestGetCommonDominator1Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BasicBlockTestGetCommonDominator1Test, base: TestWithIsolateAndZone);

impl BasicBlockTestGetCommonDominator1Test {
    pub unsafe fn test_body(&self) {
        rt::local!(b = BasicBlock::construct(self.zone(), BasicBlockId::from_int(0)));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"&b".p(), c"BasicBlock::GetCommonDominator(&b, &b)".p(), Ptr::to(&mut { b }), Ptr::to(&mut BasicBlock::get_common_dominator(b, b))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                    33,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_basic_block_test_get_common_dominator1_test_test_info() {
    *BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BasicBlockTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetCommonDominator1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/schedule-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 31)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/schedule-unittest.cc".p(), 31), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/schedule-unittest.cc".p(), 31), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBasicBlockTestGetCommonDominator1Test>(TestFactoryImpl::<BasicBlockTestGetCommonDominator1Test>::new_basic_block_test_get_common_dominator1_test())).0).release().cast())
    };
}

impl BasicBlockTestGetCommonDominator1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTestGetCommonDominator1TestVtable {
    pub destroy: unsafe fn(*mut BasicBlockTestGetCommonDominator1Test),
    pub delete: unsafe fn(*mut BasicBlockTestGetCommonDominator1Test),
    pub set_up: unsafe fn(*mut BasicBlockTestGetCommonDominator1Test),
    pub tear_down: unsafe fn(*mut BasicBlockTestGetCommonDominator1Test),
    pub test_body: unsafe fn(*mut BasicBlockTestGetCommonDominator1Test),
    pub setup: unsafe fn(*mut BasicBlockTestGetCommonDominator1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR1_TEST_VTABLE: rt::Const<(
    rt::VTable<BasicBlockTestGetCommonDominator1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BasicBlockTestGetCommonDominator1TestVtable {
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
pub struct BasicBlockTestGetCommonDominator2Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BasicBlockTestGetCommonDominator2Test, base: TestWithIsolateAndZone);

impl BasicBlockTestGetCommonDominator2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(b0 = BasicBlock::construct(self.zone(), BasicBlockId::from_int(0)));
        rt::local!(b1 = BasicBlock::construct(self.zone(), BasicBlockId::from_int(1)));
        rt::local!(b2 = BasicBlock::construct(self.zone(), BasicBlockId::from_int(2)));
        b0.set_dominator_depth(0);
        b1.set_dominator(b0);
        b1.set_dominator_depth(1);
        b2.set_dominator(b1);
        b2.set_dominator_depth(2);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"&b0".p(), c"BasicBlock::GetCommonDominator(&b0, &b1)".p(), Ptr::to(&mut { b0 }), Ptr::to(&mut BasicBlock::get_common_dominator(b0, b1))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        46,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"&b0".p(), c"BasicBlock::GetCommonDominator(&b0, &b2)".p(), Ptr::to(&mut { b0 }), Ptr::to(&mut BasicBlock::get_common_dominator(b0, b2))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        47,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"&b0".p(), c"BasicBlock::GetCommonDominator(&b1, &b0)".p(), Ptr::to(&mut { b0 }), Ptr::to(&mut BasicBlock::get_common_dominator(b1, b0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        48,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"&b0".p(), c"BasicBlock::GetCommonDominator(&b2, &b0)".p(), Ptr::to(&mut { b0 }), Ptr::to(&mut BasicBlock::get_common_dominator(b2, b0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        49,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"&b1".p(), c"BasicBlock::GetCommonDominator(&b1, &b2)".p(), Ptr::to(&mut { b1 }), Ptr::to(&mut BasicBlock::get_common_dominator(b1, b2))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        50,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"&b1".p(), c"BasicBlock::GetCommonDominator(&b2, &b1)".p(), Ptr::to(&mut { b1 }), Ptr::to(&mut BasicBlock::get_common_dominator(b2, b1))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                    51,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_basic_block_test_get_common_dominator2_test_test_info() {
    *BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BasicBlockTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetCommonDominator2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/schedule-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 37)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/schedule-unittest.cc".p(), 37), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/schedule-unittest.cc".p(), 37), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBasicBlockTestGetCommonDominator2Test>(TestFactoryImpl::<BasicBlockTestGetCommonDominator2Test>::new_basic_block_test_get_common_dominator2_test())).0).release().cast())
    };
}

impl BasicBlockTestGetCommonDominator2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTestGetCommonDominator2TestVtable {
    pub destroy: unsafe fn(*mut BasicBlockTestGetCommonDominator2Test),
    pub delete: unsafe fn(*mut BasicBlockTestGetCommonDominator2Test),
    pub set_up: unsafe fn(*mut BasicBlockTestGetCommonDominator2Test),
    pub tear_down: unsafe fn(*mut BasicBlockTestGetCommonDominator2Test),
    pub test_body: unsafe fn(*mut BasicBlockTestGetCommonDominator2Test),
    pub setup: unsafe fn(*mut BasicBlockTestGetCommonDominator2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR2_TEST_VTABLE: rt::Const<(
    rt::VTable<BasicBlockTestGetCommonDominator2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BasicBlockTestGetCommonDominator2TestVtable {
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
pub struct BasicBlockTestGetCommonDominator3Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BasicBlockTestGetCommonDominator3Test, base: TestWithIsolateAndZone);

impl BasicBlockTestGetCommonDominator3Test {
    pub unsafe fn test_body(&self) {
        rt::local!(b0 = BasicBlock::construct(self.zone(), BasicBlockId::from_int(0)));
        rt::local!(b1 = BasicBlock::construct(self.zone(), BasicBlockId::from_int(1)));
        rt::local!(b2 = BasicBlock::construct(self.zone(), BasicBlockId::from_int(2)));
        rt::local!(b3 = BasicBlock::construct(self.zone(), BasicBlockId::from_int(3)));
        b0.set_dominator_depth(0);
        b1.set_dominator(b0);
        b1.set_dominator_depth(1);
        b2.set_dominator(b0);
        b2.set_dominator_depth(1);
        b3.set_dominator(b2);
        b3.set_dominator_depth(2);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"&b0".p(), c"BasicBlock::GetCommonDominator(&b1, &b3)".p(), Ptr::to(&mut { b0 }), Ptr::to(&mut BasicBlock::get_common_dominator(b1, b3))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        67,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"&b0".p(), c"BasicBlock::GetCommonDominator(&b3, &b1)".p(), Ptr::to(&mut { b0 }), Ptr::to(&mut BasicBlock::get_common_dominator(b3, b1))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                    68,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_basic_block_test_get_common_dominator3_test_test_info() {
    *BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BasicBlockTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetCommonDominator3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/schedule-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/schedule-unittest.cc".p(), 55), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/schedule-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBasicBlockTestGetCommonDominator3Test>(TestFactoryImpl::<BasicBlockTestGetCommonDominator3Test>::new_basic_block_test_get_common_dominator3_test())).0).release().cast())
    };
}

impl BasicBlockTestGetCommonDominator3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTestGetCommonDominator3TestVtable {
    pub destroy: unsafe fn(*mut BasicBlockTestGetCommonDominator3Test),
    pub delete: unsafe fn(*mut BasicBlockTestGetCommonDominator3Test),
    pub set_up: unsafe fn(*mut BasicBlockTestGetCommonDominator3Test),
    pub tear_down: unsafe fn(*mut BasicBlockTestGetCommonDominator3Test),
    pub test_body: unsafe fn(*mut BasicBlockTestGetCommonDominator3Test),
    pub setup: unsafe fn(*mut BasicBlockTestGetCommonDominator3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR3_TEST_VTABLE: rt::Const<(
    rt::VTable<BasicBlockTestGetCommonDominator3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BasicBlockTestGetCommonDominator3TestVtable {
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
pub struct ScheduleTest {
    pub base: TestWithZone,
}

rt::derives!(ScheduleTest, base: TestWithZone);

impl ScheduleTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULE_TEST_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestVtable {
    pub destroy: unsafe fn(*mut ScheduleTest),
    pub delete: unsafe fn(*mut ScheduleTest),
    pub set_up: unsafe fn(*mut ScheduleTest),
    pub tear_down: unsafe fn(*mut ScheduleTest),
    pub test_body: unsafe fn(*mut ScheduleTest),
    pub setup: unsafe fn(*mut ScheduleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULE_TEST_VTABLE: rt::Const<(rt::VTable<ScheduleTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScheduleTestVtable {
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

pub static CALL_OPERATOR: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_call_operator() {
    CALL_OPERATOR.start().construct(
        IrOpcodeValue::Call as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockCall".p(),
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

pub static BRANCH_OPERATOR: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_branch_operator() {
    BRANCH_OPERATOR.start().construct(
        IrOpcodeValue::Branch as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockBranch".p(),
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

pub static DUMMY_OPERATOR: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_dummy_operator() {
    DUMMY_OPERATOR.start().construct(
        IrOpcodeValue::Parameter as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Dummy".p(),
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestConstructorTest {
    pub base: ScheduleTest,
}

rt::derives!(ScheduleTestConstructorTest, base: ScheduleTest);

impl ScheduleTestConstructorTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut schedule.start()),
            BasicBlock,
            c"schedule.start()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            86
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"schedule.start()".p(), c"schedule.GetBlockById(BasicBlock::Id::FromInt(0))".p(), Ptr::to(&mut schedule.start()), Ptr::to(&mut schedule.get_block_by_id(BasicBlockId::from_int(0)))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        88,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut schedule.end()),
            BasicBlock,
            c"schedule.end()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            89
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"schedule.end()".p(), c"schedule.GetBlockById(BasicBlock::Id::FromInt(1))".p(), Ptr::to(&mut schedule.end()), Ptr::to(&mut schedule.get_block_by_id(BasicBlockId::from_int(1)))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        90,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne_2!(
            Ptr::to(&mut schedule.start()),
            Ptr::to(&mut schedule.end()),
            BasicBlock,
            c"schedule.start()",
            c"schedule.end()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            91
        );
    }
}

pub static SCHEDULE_TEST_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_constructor_test_test_info() {
    *SCHEDULE_TEST_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScheduleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Constructor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    84,
                ))
                .0,
            ),
            get_type_id_schedule_test(),
            SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                84,
            ),
            SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                84,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScheduleTestConstructorTest>(
                    TestFactoryImpl::<ScheduleTestConstructorTest>::new_schedule_test_constructor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ScheduleTestConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScheduleTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULE_TEST_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScheduleTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestConstructorTestVtable {
    pub destroy: unsafe fn(*mut ScheduleTestConstructorTest),
    pub delete: unsafe fn(*mut ScheduleTestConstructorTest),
    pub set_up: unsafe fn(*mut ScheduleTestConstructorTest),
    pub tear_down: unsafe fn(*mut ScheduleTestConstructorTest),
    pub test_body: unsafe fn(*mut ScheduleTestConstructorTest),
    pub setup: unsafe fn(*mut ScheduleTestConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULE_TEST_CONSTRUCTOR_TEST_VTABLE: rt::Const<(rt::VTable<ScheduleTestConstructorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ScheduleTestConstructorTestVtable {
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
pub struct ScheduleTestAddNodeTest {
    pub base: ScheduleTest,
}

rt::derives!(ScheduleTestAddNodeTest, base: ScheduleTest);

impl ScheduleTestAddNodeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let start = schedule.start();
        let node0 = Node::make(self.zone(), 0, DUMMY_OPERATOR.p(), 0, Ptr::null(), false);
        expect_eq_6!(
            Ptr::null(),
            schedule.block(node0),
            BasicBlock,
            c"schedule.block(node0)",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            100
        );
        schedule.add_node(start, node0);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"start".p(), c"schedule.block(node0)".p(), start.p(), Ptr::to(&mut schedule.block(node0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        102,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(node0)).call_2::<BasicBlock, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"*start".p(), start));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        103,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let node1 = Node::make(self.zone(), 1, DUMMY_OPERATOR.p(), 0, Ptr::null(), false);
        expect_eq_6!(
            Ptr::null(),
            schedule.block(node1),
            BasicBlock,
            c"schedule.block(node1)",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            106
        );
        schedule.add_node(start, node1);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"start".p(), c"schedule.block(node1)".p(), start.p(), Ptr::to(&mut schedule.block(node1))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        108,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_that_2!(
            start,
            elements_are_with_2_matchers::<_, tuple_2<Ptr<Node>, Ptr<Node>>>(node0, node1),
            BasicBlock,
            c"*start",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            109
        );
        expect_true_2!(
            schedule.same_basic_block(node0, node1),
            c"../../test/unittests/compiler/schedule-unittest.cc",
            c"schedule.SameBasicBlock(node0, node1)",
            111
        );
    }
}

pub static SCHEDULE_TEST_ADD_NODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_add_node_test_test_info() {
    *SCHEDULE_TEST_ADD_NODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScheduleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AddNode".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    95,
                ))
                .0,
            ),
            get_type_id_schedule_test(),
            SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                95,
            ),
            SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                95,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScheduleTestAddNodeTest>(TestFactoryImpl::<
                    ScheduleTestAddNodeTest,
                >::new_schedule_test_add_node_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ScheduleTestAddNodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScheduleTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULE_TEST_ADD_NODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScheduleTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestAddNodeTestVtable {
    pub destroy: unsafe fn(*mut ScheduleTestAddNodeTest),
    pub delete: unsafe fn(*mut ScheduleTestAddNodeTest),
    pub set_up: unsafe fn(*mut ScheduleTestAddNodeTest),
    pub tear_down: unsafe fn(*mut ScheduleTestAddNodeTest),
    pub test_body: unsafe fn(*mut ScheduleTestAddNodeTest),
    pub setup: unsafe fn(*mut ScheduleTestAddNodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULE_TEST_ADD_NODE_TEST_VTABLE: rt::Const<(rt::VTable<ScheduleTestAddNodeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ScheduleTestAddNodeTestVtable {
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
pub struct ScheduleTestAddGotoTest {
    pub base: ScheduleTest,
}

rt::derives!(ScheduleTestAddGotoTest, base: ScheduleTest);

impl ScheduleTestAddGotoTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let start = schedule.start();
        let end = schedule.end();
        let block = schedule.new_basic_block();
        schedule.add_goto(start, block);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut start.predecessor_count()),
            u32,
            usize,
            c"0u",
            c"start->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            123
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut start.successor_count()),
            u32,
            usize,
            c"1u",
            c"start->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            124
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"block".p(), c"start->SuccessorAt(0)".p(), block.p(), Ptr::to(&mut start.successor_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        125,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<BasicBlock>>>(block)).call_2::<BasicBlockVector, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, Ptr<BasicBlock>, 0>(c"start->successors()".p(), start.successors_mut()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        126,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut block.predecessor_count()),
            u32,
            usize,
            c"1u",
            c"block->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            128
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut block.successor_count()),
            u32,
            usize,
            c"0u",
            c"block->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            129
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"start".p(), c"block->PredecessorAt(0)".p(), start.p(), Ptr::to(&mut block.predecessor_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        130,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<BasicBlock>>>(start)).call_2::<BasicBlockVector, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, Ptr<BasicBlock>, 0>(c"block->predecessors()".p(), block.predecessors_mut()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        131,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut end.predecessor_count()),
            u32,
            usize,
            c"0u",
            c"end->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            133
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut end.successor_count()),
            u32,
            usize,
            c"0u",
            c"end->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            134
        );
    }
}

pub static SCHEDULE_TEST_ADD_GOTO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_add_goto_test_test_info() {
    *SCHEDULE_TEST_ADD_GOTO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScheduleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AddGoto".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    115,
                ))
                .0,
            ),
            get_type_id_schedule_test(),
            SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                115,
            ),
            SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                115,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScheduleTestAddGotoTest>(TestFactoryImpl::<
                    ScheduleTestAddGotoTest,
                >::new_schedule_test_add_goto_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ScheduleTestAddGotoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScheduleTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULE_TEST_ADD_GOTO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScheduleTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestAddGotoTestVtable {
    pub destroy: unsafe fn(*mut ScheduleTestAddGotoTest),
    pub delete: unsafe fn(*mut ScheduleTestAddGotoTest),
    pub set_up: unsafe fn(*mut ScheduleTestAddGotoTest),
    pub tear_down: unsafe fn(*mut ScheduleTestAddGotoTest),
    pub test_body: unsafe fn(*mut ScheduleTestAddGotoTest),
    pub setup: unsafe fn(*mut ScheduleTestAddGotoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULE_TEST_ADD_GOTO_TEST_VTABLE: rt::Const<(rt::VTable<ScheduleTestAddGotoTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ScheduleTestAddGotoTestVtable {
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
pub struct ScheduleTestAddCallTest {
    pub base: ScheduleTest,
}

rt::derives!(ScheduleTestAddCallTest, base: ScheduleTest);

impl ScheduleTestAddCallTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let start = schedule.start();
        let call = Node::make(self.zone(), 0, CALL_OPERATOR.p(), 0, Ptr::null(), false);
        let sblock = schedule.new_basic_block();
        let eblock = schedule.new_basic_block();
        schedule.add_call(start, call, sblock, eblock);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"start".p(), c"schedule.block(call)".p(), start.p(), Ptr::to(&mut schedule.block(call))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        147,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut start.predecessor_count()),
            u32,
            usize,
            c"0u",
            c"start->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            149
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut start.successor_count()),
            u32,
            usize,
            c"2u",
            c"start->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            150
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"sblock".p(), c"start->SuccessorAt(0)".p(), sblock.p(), Ptr::to(&mut start.successor_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        151,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"eblock".p(), c"start->SuccessorAt(1)".p(), eblock.p(), Ptr::to(&mut start.successor_at(1))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        152,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_that_2!(
            start.successors_mut(),
            elements_are_with_2_matchers::<_, tuple_2<Ptr<BasicBlock>, Ptr<BasicBlock>>>(sblock, eblock),
            BasicBlockVector,
            c"start->successors()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            153
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut sblock.predecessor_count()),
            u32,
            usize,
            c"1u",
            c"sblock->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            155
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut sblock.successor_count()),
            u32,
            usize,
            c"0u",
            c"sblock->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            156
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"start".p(), c"sblock->PredecessorAt(0)".p(), start.p(), Ptr::to(&mut sblock.predecessor_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        157,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<BasicBlock>>>(start)).call_2::<BasicBlockVector, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, Ptr<BasicBlock>, 0>(c"sblock->predecessors()".p(), sblock.predecessors_mut()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        158,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut eblock.predecessor_count()),
            u32,
            usize,
            c"1u",
            c"eblock->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            160
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut eblock.successor_count()),
            u32,
            usize,
            c"0u",
            c"eblock->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            161
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"start".p(), c"eblock->PredecessorAt(0)".p(), start.p(), Ptr::to(&mut eblock.predecessor_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        162,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<BasicBlock>>>(start)).call_2::<BasicBlockVector, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, Ptr<BasicBlock>, 0>(c"eblock->predecessors()".p(), eblock.predecessors_mut()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                    163,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SCHEDULE_TEST_ADD_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_add_call_test_test_info() {
    *SCHEDULE_TEST_ADD_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScheduleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AddCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    138,
                ))
                .0,
            ),
            get_type_id_schedule_test(),
            SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                138,
            ),
            SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                138,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScheduleTestAddCallTest>(TestFactoryImpl::<
                    ScheduleTestAddCallTest,
                >::new_schedule_test_add_call_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ScheduleTestAddCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScheduleTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULE_TEST_ADD_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScheduleTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestAddCallTestVtable {
    pub destroy: unsafe fn(*mut ScheduleTestAddCallTest),
    pub delete: unsafe fn(*mut ScheduleTestAddCallTest),
    pub set_up: unsafe fn(*mut ScheduleTestAddCallTest),
    pub tear_down: unsafe fn(*mut ScheduleTestAddCallTest),
    pub test_body: unsafe fn(*mut ScheduleTestAddCallTest),
    pub setup: unsafe fn(*mut ScheduleTestAddCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULE_TEST_ADD_CALL_TEST_VTABLE: rt::Const<(rt::VTable<ScheduleTestAddCallTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ScheduleTestAddCallTestVtable {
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
pub struct ScheduleTestAddBranchTest {
    pub base: ScheduleTest,
}

rt::derives!(ScheduleTestAddBranchTest, base: ScheduleTest);

impl ScheduleTestAddBranchTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let start = schedule.start();
        let branch = Node::make(self.zone(), 0, BRANCH_OPERATOR.p(), 0, Ptr::null(), false);
        let tblock = schedule.new_basic_block();
        let fblock = schedule.new_basic_block();
        schedule.add_branch(start, branch, tblock, fblock);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"start".p(), c"schedule.block(branch)".p(), start.p(), Ptr::to(&mut schedule.block(branch))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        176,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut start.predecessor_count()),
            u32,
            usize,
            c"0u",
            c"start->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            178
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut start.successor_count()),
            u32,
            usize,
            c"2u",
            c"start->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            179
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"tblock".p(), c"start->SuccessorAt(0)".p(), tblock.p(), Ptr::to(&mut start.successor_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        180,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"fblock".p(), c"start->SuccessorAt(1)".p(), fblock.p(), Ptr::to(&mut start.successor_at(1))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        181,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_that_2!(
            start.successors_mut(),
            elements_are_with_2_matchers::<_, tuple_2<Ptr<BasicBlock>, Ptr<BasicBlock>>>(tblock, fblock),
            BasicBlockVector,
            c"start->successors()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            182
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut tblock.predecessor_count()),
            u32,
            usize,
            c"1u",
            c"tblock->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            184
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut tblock.successor_count()),
            u32,
            usize,
            c"0u",
            c"tblock->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            185
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"start".p(), c"tblock->PredecessorAt(0)".p(), start.p(), Ptr::to(&mut tblock.predecessor_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        186,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<BasicBlock>>>(start)).call_2::<BasicBlockVector, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, Ptr<BasicBlock>, 0>(c"tblock->predecessors()".p(), tblock.predecessors_mut()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        187,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut fblock.predecessor_count()),
            u32,
            usize,
            c"1u",
            c"fblock->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            189
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut fblock.successor_count()),
            u32,
            usize,
            c"0u",
            c"fblock->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            190
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"start".p(), c"fblock->PredecessorAt(0)".p(), start.p(), Ptr::to(&mut fblock.predecessor_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        191,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<BasicBlock>>>(start)).call_2::<BasicBlockVector, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, Ptr<BasicBlock>, 0>(c"fblock->predecessors()".p(), fblock.predecessors_mut()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                    192,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SCHEDULE_TEST_ADD_BRANCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_add_branch_test_test_info() {
    *SCHEDULE_TEST_ADD_BRANCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScheduleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AddBranch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    167,
                ))
                .0,
            ),
            get_type_id_schedule_test(),
            SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                167,
            ),
            SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                167,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScheduleTestAddBranchTest>(
                    TestFactoryImpl::<ScheduleTestAddBranchTest>::new_schedule_test_add_branch_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ScheduleTestAddBranchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScheduleTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULE_TEST_ADD_BRANCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScheduleTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestAddBranchTestVtable {
    pub destroy: unsafe fn(*mut ScheduleTestAddBranchTest),
    pub delete: unsafe fn(*mut ScheduleTestAddBranchTest),
    pub set_up: unsafe fn(*mut ScheduleTestAddBranchTest),
    pub tear_down: unsafe fn(*mut ScheduleTestAddBranchTest),
    pub test_body: unsafe fn(*mut ScheduleTestAddBranchTest),
    pub setup: unsafe fn(*mut ScheduleTestAddBranchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULE_TEST_ADD_BRANCH_TEST_VTABLE: rt::Const<(rt::VTable<ScheduleTestAddBranchTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ScheduleTestAddBranchTestVtable {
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
pub struct ScheduleTestAddReturnTest {
    pub base: ScheduleTest,
}

rt::derives!(ScheduleTestAddReturnTest, base: ScheduleTest);

impl ScheduleTestAddReturnTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let start = schedule.start();
        let end = schedule.end();
        let node = Node::make(self.zone(), 0, DUMMY_OPERATOR.p(), 0, Ptr::null(), false);
        schedule.add_return(start, node);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut start.predecessor_count()),
            u32,
            usize,
            c"0u",
            c"start->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            204
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut start.successor_count()),
            u32,
            usize,
            c"1u",
            c"start->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            205
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"end".p(), c"start->SuccessorAt(0)".p(), end.p(), Ptr::to(&mut start.successor_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        206,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<BasicBlock>>>(end)).call_2::<BasicBlockVector, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, Ptr<BasicBlock>, 0>(c"start->successors()".p(), start.successors_mut()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                    207,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SCHEDULE_TEST_ADD_RETURN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_add_return_test_test_info() {
    *SCHEDULE_TEST_ADD_RETURN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScheduleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AddReturn".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    196,
                ))
                .0,
            ),
            get_type_id_schedule_test(),
            SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                196,
            ),
            SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                196,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScheduleTestAddReturnTest>(
                    TestFactoryImpl::<ScheduleTestAddReturnTest>::new_schedule_test_add_return_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ScheduleTestAddReturnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScheduleTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULE_TEST_ADD_RETURN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScheduleTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestAddReturnTestVtable {
    pub destroy: unsafe fn(*mut ScheduleTestAddReturnTest),
    pub delete: unsafe fn(*mut ScheduleTestAddReturnTest),
    pub set_up: unsafe fn(*mut ScheduleTestAddReturnTest),
    pub tear_down: unsafe fn(*mut ScheduleTestAddReturnTest),
    pub test_body: unsafe fn(*mut ScheduleTestAddReturnTest),
    pub setup: unsafe fn(*mut ScheduleTestAddReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULE_TEST_ADD_RETURN_TEST_VTABLE: rt::Const<(rt::VTable<ScheduleTestAddReturnTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ScheduleTestAddReturnTestVtable {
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
pub struct ScheduleTestInsertBranchTest {
    pub base: ScheduleTest,
}

rt::derives!(ScheduleTestInsertBranchTest, base: ScheduleTest);

impl ScheduleTestInsertBranchTest {
    pub unsafe fn test_body(&self) {
        rt::local!(schedule = Schedule::construct(self.zone(), 0));
        let start = schedule.start();
        let end = schedule.end();
        let node = Node::make(self.zone(), 0, DUMMY_OPERATOR.p(), 0, Ptr::null(), false);
        let branch = Node::make(self.zone(), 0, BRANCH_OPERATOR.p(), 0, Ptr::null(), false);
        let tblock = schedule.new_basic_block();
        let fblock = schedule.new_basic_block();
        let mblock = schedule.new_basic_block();
        schedule.add_return(start, node);
        schedule.add_goto(tblock, mblock);
        schedule.add_goto(fblock, mblock);
        schedule.insert_branch(start, mblock, branch, tblock, fblock);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut start.predecessor_count()),
            u32,
            usize,
            c"0u",
            c"start->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            227
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut start.successor_count()),
            u32,
            usize,
            c"2u",
            c"start->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            228
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"tblock".p(), c"start->SuccessorAt(0)".p(), tblock.p(), Ptr::to(&mut start.successor_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        229,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"fblock".p(), c"start->SuccessorAt(1)".p(), fblock.p(), Ptr::to(&mut start.successor_at(1))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        230,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_that_2!(
            start.successors_mut(),
            elements_are_with_2_matchers::<_, tuple_2<Ptr<BasicBlock>, Ptr<BasicBlock>>>(tblock, fblock),
            BasicBlockVector,
            c"start->successors()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            231
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut mblock.predecessor_count()),
            u32,
            usize,
            c"2u",
            c"mblock->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            233
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut mblock.successor_count()),
            u32,
            usize,
            c"1u",
            c"mblock->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            234
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"end".p(), c"mblock->SuccessorAt(0)".p(), end.p(), Ptr::to(&mut mblock.successor_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        235,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_that_2!(
            mblock.predecessors_mut(),
            elements_are_with_2_matchers::<_, tuple_2<Ptr<BasicBlock>, Ptr<BasicBlock>>>(tblock, fblock),
            BasicBlockVector,
            c"mblock->predecessors()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            236
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<BasicBlock>>>(end)).call_2::<BasicBlockVector, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, Ptr<BasicBlock>, 0>(c"mblock->successors()".p(), mblock.successors_mut()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        237,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut end.predecessor_count()),
            u32,
            usize,
            c"1u",
            c"end->PredecessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            239
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut end.successor_count()),
            u32,
            usize,
            c"0u",
            c"end->SuccessorCount()",
            c"../../test/unittests/compiler/schedule-unittest.cc",
            240
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BasicBlock>, Ptr<BasicBlock>, ()>(c"mblock".p(), c"end->PredecessorAt(0)".p(), mblock.p(), Ptr::to(&mut end.predecessor_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                        241,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<BasicBlock>>>(mblock)).call_2::<BasicBlockVector, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, Ptr<BasicBlock>, 0>(c"end->predecessors()".p(), end.predecessors_mut()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                    242,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SCHEDULE_TEST_INSERT_BRANCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_insert_branch_test_test_info() {
    *SCHEDULE_TEST_INSERT_BRANCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScheduleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InsertBranch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    211,
                ))
                .0,
            ),
            get_type_id_schedule_test(),
            SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                211,
            ),
            SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".p(),
                211,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScheduleTestInsertBranchTest>(
                    TestFactoryImpl::<ScheduleTestInsertBranchTest>::new_schedule_test_insert_branch_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ScheduleTestInsertBranchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScheduleTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCHEDULE_TEST_INSERT_BRANCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScheduleTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestInsertBranchTestVtable {
    pub destroy: unsafe fn(*mut ScheduleTestInsertBranchTest),
    pub delete: unsafe fn(*mut ScheduleTestInsertBranchTest),
    pub set_up: unsafe fn(*mut ScheduleTestInsertBranchTest),
    pub tear_down: unsafe fn(*mut ScheduleTestInsertBranchTest),
    pub test_body: unsafe fn(*mut ScheduleTestInsertBranchTest),
    pub setup: unsafe fn(*mut ScheduleTestInsertBranchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCHEDULE_TEST_INSERT_BRANCH_TEST_VTABLE: rt::Const<(rt::VTable<ScheduleTestInsertBranchTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ScheduleTestInsertBranchTestVtable {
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
