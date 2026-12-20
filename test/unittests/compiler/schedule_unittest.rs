// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/schedule-unittest.cc

use crate::lib::memory::{
    UniquePtrBasicBlockTestConstructorTest, UniquePtrBasicBlockTestGetCommonDominator1Test,
    UniquePtrBasicBlockTestGetCommonDominator2Test, UniquePtrBasicBlockTestGetCommonDominator3Test,
    UniquePtrScheduleTestAddBranchTest, UniquePtrScheduleTestAddCallTest, UniquePtrScheduleTestAddGotoTest,
    UniquePtrScheduleTestAddNodeTest, UniquePtrScheduleTestAddReturnTest, UniquePtrScheduleTestConstructorTest,
    UniquePtrScheduleTestInsertBranchTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple;
use crate::src::base::flags::Flags;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::schedule::{BasicBlock, BasicBlockId, Schedule};
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_schedule_test, get_type_id_test_with_isolate_and_zone,
};
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixinVtable, WithInternalIsolateMixin,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable, WithZoneMixin,
    WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, ElementsAreMatcherBasicBlock, ElementsAreMatcherNode, PredicateFormatterFromMatcher,
    PredicateFormatterFromMatcherBasicBlock, PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher, elements_are,
    elements_are_3, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_mutrtcvoid,
    cmp_helper_ne_ptr_ptr,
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
pub struct BasicBlockTestConstructorTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BasicBlockTestConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let id = RandomNumberGenerator::next_int(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::random_number_generator(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        rt::local!(
            b = BasicBlock::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                BasicBlockId::from_int(id)
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BasicBlock::deferred(b)),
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
                            __data: c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        23,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"b.deferred()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"b.dominator_depth()".as_ptr(),
                &0,
                &BasicBlock::dominator_depth(b),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<BasicBlock>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"b.dominator()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                BasicBlock::dominator(b),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<BasicBlock>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"b.rpo_next()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                BasicBlock::rpo_next(b),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"id".as_ptr(),
                c"b.id().ToInt()".as_ptr(),
                &raw const id,
                &BasicBlock::id(b).to_int(),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        27,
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
        rt::temp!(t_4, UniquePtrBasicBlockTestConstructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BasicBlockTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Constructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrBasicBlockTestConstructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BasicBlockTestConstructorTest>>(
                    TestFactoryImplVtable::<BasicBlockTestConstructorTest>::new_basic_block_test_constructor_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicBlockTestConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BASIC_BLOCK_TEST_CONSTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
        type_info: std::ptr::null(),
        slots: BasicBlockTestConstructorTestVtable {
            destroy: BasicBlockTestConstructorTest::destroy,
            delete: |p0| unsafe {
                BasicBlockTestConstructorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BasicBlockTestConstructorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTestGetCommonDominator1Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BasicBlockTestGetCommonDominator1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            b = BasicBlock::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                BasicBlockId::from_int(0)
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"&b".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b, &b)".as_ptr(),
                &{ b },
                &BasicBlock::get_common_dominator(b, b),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_basic_block_test_get_common_dominator1_test_test_info() {
    *BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBasicBlockTestGetCommonDominator1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BasicBlockTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetCommonDominator1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    31,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                31,
            ),
            UniquePtrBasicBlockTestGetCommonDominator1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BasicBlockTestGetCommonDominator1Test>>(TestFactoryImplVtable::<BasicBlockTestGetCommonDominator1Test>::new_basic_block_test_get_common_dominator1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicBlockTestGetCommonDominator1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: BasicBlockTestGetCommonDominator1TestVtable {
        destroy: BasicBlockTestGetCommonDominator1Test::destroy,
        delete: |p0| unsafe {
            BasicBlockTestGetCommonDominator1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BasicBlockTestGetCommonDominator1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTestGetCommonDominator2Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BasicBlockTestGetCommonDominator2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            b0 = BasicBlock::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                BasicBlockId::from_int(0)
            )
        );
        rt::local!(
            b1 = BasicBlock::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                BasicBlockId::from_int(1)
            )
        );
        rt::local!(
            b2 = BasicBlock::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                BasicBlockId::from_int(2)
            )
        );
        BasicBlock::set_dominator_depth(b0, 0);
        BasicBlock::set_dominator(b1, b0);
        BasicBlock::set_dominator_depth(b1, 1);
        BasicBlock::set_dominator(b2, b1);
        BasicBlock::set_dominator_depth(b2, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"&b0".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b0, &b1)".as_ptr(),
                &{ b0 },
                &BasicBlock::get_common_dominator(b0, b1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"&b0".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b0, &b2)".as_ptr(),
                &{ b0 },
                &BasicBlock::get_common_dominator(b0, b2),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"&b0".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b1, &b0)".as_ptr(),
                &{ b0 },
                &BasicBlock::get_common_dominator(b1, b0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"&b0".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b2, &b0)".as_ptr(),
                &{ b0 },
                &BasicBlock::get_common_dominator(b2, b0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"&b1".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b1, &b2)".as_ptr(),
                &{ b1 },
                &BasicBlock::get_common_dominator(b1, b2),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"&b1".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b2, &b1)".as_ptr(),
                &{ b1 },
                &BasicBlock::get_common_dominator(b2, b1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_basic_block_test_get_common_dominator2_test_test_info() {
    *BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBasicBlockTestGetCommonDominator2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BasicBlockTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetCommonDominator2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                37,
            ),
            UniquePtrBasicBlockTestGetCommonDominator2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BasicBlockTestGetCommonDominator2Test>>(TestFactoryImplVtable::<BasicBlockTestGetCommonDominator2Test>::new_basic_block_test_get_common_dominator2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicBlockTestGetCommonDominator2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: BasicBlockTestGetCommonDominator2TestVtable {
        destroy: BasicBlockTestGetCommonDominator2Test::destroy,
        delete: |p0| unsafe {
            BasicBlockTestGetCommonDominator2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BasicBlockTestGetCommonDominator2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTestGetCommonDominator3Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BasicBlockTestGetCommonDominator3Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            b0 = BasicBlock::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                BasicBlockId::from_int(0)
            )
        );
        rt::local!(
            b1 = BasicBlock::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                BasicBlockId::from_int(1)
            )
        );
        rt::local!(
            b2 = BasicBlock::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                BasicBlockId::from_int(2)
            )
        );
        rt::local!(
            b3 = BasicBlock::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                BasicBlockId::from_int(3)
            )
        );
        BasicBlock::set_dominator_depth(b0, 0);
        BasicBlock::set_dominator(b1, b0);
        BasicBlock::set_dominator_depth(b1, 1);
        BasicBlock::set_dominator(b2, b0);
        BasicBlock::set_dominator_depth(b2, 1);
        BasicBlock::set_dominator(b3, b2);
        BasicBlock::set_dominator_depth(b3, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"&b0".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b1, &b3)".as_ptr(),
                &{ b0 },
                &BasicBlock::get_common_dominator(b1, b3),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"&b0".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b3, &b1)".as_ptr(),
                &{ b0 },
                &BasicBlock::get_common_dominator(b3, b1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_basic_block_test_get_common_dominator3_test_test_info() {
    *BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBasicBlockTestGetCommonDominator3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BasicBlockTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetCommonDominator3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                55,
            ),
            UniquePtrBasicBlockTestGetCommonDominator3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BasicBlockTestGetCommonDominator3Test>>(TestFactoryImplVtable::<BasicBlockTestGetCommonDominator3Test>::new_basic_block_test_get_common_dominator3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicBlockTestGetCommonDominator3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BASIC_BLOCK_TEST_GET_COMMON_DOMINATOR3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: BasicBlockTestGetCommonDominator3TestVtable {
        destroy: BasicBlockTestGetCommonDominator3Test::destroy,
        delete: |p0| unsafe {
            BasicBlockTestGetCommonDominator3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BasicBlockTestGetCommonDominator3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl ScheduleTest {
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
        *(this as *mut *const rt::Table) = &raw const SCHEDULE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: ScheduleTestVtable {
        destroy: ScheduleTest::destroy,
        delete: |p0| unsafe {
            ScheduleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static CALL_OPERATOR: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_call_operator() {
    Operator::construct(
        CALL_OPERATOR.start(),
        IrOpcodeValue::Call as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockCall".as_ptr(),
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
    Operator::construct(
        BRANCH_OPERATOR.start(),
        IrOpcodeValue::Branch as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockBranch".as_ptr(),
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
    Operator::construct(
        DUMMY_OPERATOR.start(),
        IrOpcodeValue::Parameter as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Dummy".as_ptr(),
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

impl ScheduleTestConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<BasicBlock>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"schedule.start()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &Schedule::start(schedule),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"schedule.start()".as_ptr(),
                c"schedule.GetBlockById(BasicBlock::Id::FromInt(0))".as_ptr(),
                &Schedule::start(schedule),
                &Schedule::get_block_by_id(schedule, BasicBlockId::from_int(0)),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<BasicBlock>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"schedule.end()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &Schedule::end(schedule),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"schedule.end()".as_ptr(),
                c"schedule.GetBlockById(BasicBlock::Id::FromInt(1))".as_ptr(),
                &Schedule::end(schedule),
                &Schedule::get_block_by_id(schedule, BasicBlockId::from_int(1)),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_ptr::<BasicBlock>(
                &raw mut gtest_ar,
                c"schedule.start()".as_ptr(),
                c"schedule.end()".as_ptr(),
                &Schedule::start(schedule),
                &Schedule::end(schedule),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SCHEDULE_TEST_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_constructor_test_test_info() {
    *SCHEDULE_TEST_CONSTRUCTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScheduleTestConstructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Constructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            get_type_id_schedule_test(),
            SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                84,
            ),
            UniquePtrScheduleTestConstructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScheduleTestConstructorTest>>(
                    TestFactoryImplVtable::<ScheduleTestConstructorTest>::new_schedule_test_constructor_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScheduleTestConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScheduleTest::construct(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULE_TEST_CONSTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScheduleTest::destroy(this as *mut ScheduleTest); }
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
        type_info: std::ptr::null(),
        slots: ScheduleTestConstructorTestVtable {
            destroy: ScheduleTestConstructorTest::destroy,
            delete: |p0| unsafe {
                ScheduleTestConstructorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ScheduleTestConstructorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestAddNodeTest {
    pub base: ScheduleTest,
}

impl ScheduleTestAddNodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let start = Schedule::start(schedule);
        let node0 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            DUMMY_OPERATOR.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<BasicBlock>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"schedule.block(node0)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                Schedule::block(schedule, node0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Schedule::add_node(schedule, start, node0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"schedule.block(node0)".as_ptr(),
                &raw const start,
                &Schedule::block(schedule, node0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                BasicBlock,
                ElementsAreMatcher<tuple<*mut Node>>,
                1,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(
                    node0
                )),
                c"*start".as_ptr(),
                start,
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let node1 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            DUMMY_OPERATOR.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<BasicBlock>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"schedule.block(node1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                Schedule::block(schedule, node1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Schedule::add_node(schedule, start, node1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"schedule.block(node1)".as_ptr(),
                &raw const start,
                &Schedule::block(schedule, node1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherNode>::call::<BasicBlock, ElementsAreMatcherNode, 2, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherNode>(elements_are::<*mut Node>(
                    node0, node1,
                )),
                c"*start".as_ptr(),
                start,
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Schedule::same_basic_block(schedule, node0, node1)),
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
                            __data: c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule.SameBasicBlock(node0, node1)".as_ptr(),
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

pub static SCHEDULE_TEST_ADD_NODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_add_node_test_test_info() {
    *SCHEDULE_TEST_ADD_NODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScheduleTestAddNodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            get_type_id_schedule_test(),
            SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                95,
            ),
            UniquePtrScheduleTestAddNodeTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<ScheduleTestAddNodeTest>>(TestFactoryImplVtable::<
                        ScheduleTestAddNodeTest,
                    >::new_schedule_test_add_node_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScheduleTestAddNodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScheduleTest::construct(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) = &raw const SCHEDULE_TEST_ADD_NODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScheduleTest::destroy(this as *mut ScheduleTest); }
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
        type_info: std::ptr::null(),
        slots: ScheduleTestAddNodeTestVtable {
            destroy: ScheduleTestAddNodeTest::destroy,
            delete: |p0| unsafe {
                ScheduleTestAddNodeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ScheduleTestAddNodeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestAddGotoTest {
    pub base: ScheduleTest,
}

impl ScheduleTestAddGotoTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let start = Schedule::start(schedule);
        let end = Schedule::end(schedule);
        let block = Schedule::new_basic_block(schedule);
        Schedule::add_goto(schedule, start, block);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"start->PredecessorCount()".as_ptr(),
                &0,
                &BasicBlock::predecessor_count(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"start->SuccessorCount()".as_ptr(),
                &1,
                &BasicBlock::successor_count(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"block".as_ptr(),
                c"start->SuccessorAt(0)".as_ptr(),
                &raw const block,
                &BasicBlock::successor_at(start, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherBasicBlock::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcher<tuple<*mut BasicBlock>>,
                1,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut BasicBlock>>>(
                    elements_are_3::<*mut BasicBlock>(block),
                ),
                c"start->successors()".as_ptr(),
                BasicBlock::successors(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"block->PredecessorCount()".as_ptr(),
                &1,
                &BasicBlock::predecessor_count(block),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"block->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::successor_count(block),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"block->PredecessorAt(0)".as_ptr(),
                &raw const start,
                &BasicBlock::predecessor_at(block, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherBasicBlock::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcher<tuple<*mut BasicBlock>>,
                1,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut BasicBlock>>>(
                    elements_are_3::<*mut BasicBlock>(start),
                ),
                c"block->predecessors()".as_ptr(),
                BasicBlock::predecessors(block),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"end->PredecessorCount()".as_ptr(),
                &0,
                &BasicBlock::predecessor_count(end),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"end->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::successor_count(end),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SCHEDULE_TEST_ADD_GOTO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_add_goto_test_test_info() {
    *SCHEDULE_TEST_ADD_GOTO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScheduleTestAddGotoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddGoto".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            get_type_id_schedule_test(),
            SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                115,
            ),
            UniquePtrScheduleTestAddGotoTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<ScheduleTestAddGotoTest>>(TestFactoryImplVtable::<
                        ScheduleTestAddGotoTest,
                    >::new_schedule_test_add_goto_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScheduleTestAddGotoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScheduleTest::construct(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) = &raw const SCHEDULE_TEST_ADD_GOTO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScheduleTest::destroy(this as *mut ScheduleTest); }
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
        type_info: std::ptr::null(),
        slots: ScheduleTestAddGotoTestVtable {
            destroy: ScheduleTestAddGotoTest::destroy,
            delete: |p0| unsafe {
                ScheduleTestAddGotoTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ScheduleTestAddGotoTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestAddCallTest {
    pub base: ScheduleTest,
}

impl ScheduleTestAddCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let start = Schedule::start(schedule);
        let call = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            CALL_OPERATOR.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let sblock = Schedule::new_basic_block(schedule);
        let eblock = Schedule::new_basic_block(schedule);
        Schedule::add_call(schedule, start, call, sblock, eblock);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"schedule.block(call)".as_ptr(),
                &raw const start,
                &Schedule::block(schedule, call),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"start->PredecessorCount()".as_ptr(),
                &0,
                &BasicBlock::predecessor_count(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"start->SuccessorCount()".as_ptr(),
                &2,
                &BasicBlock::successor_count(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"sblock".as_ptr(),
                c"start->SuccessorAt(0)".as_ptr(),
                &raw const sblock,
                &BasicBlock::successor_at(start, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"eblock".as_ptr(),
                c"start->SuccessorAt(1)".as_ptr(),
                &raw const eblock,
                &BasicBlock::successor_at(start, 1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherBasicBlock>::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcherBasicBlock,
                2,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherBasicBlock>(
                    elements_are::<*mut BasicBlock>(sblock, eblock),
                ),
                c"start->successors()".as_ptr(),
                BasicBlock::successors(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"sblock->PredecessorCount()".as_ptr(),
                &1,
                &BasicBlock::predecessor_count(sblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"sblock->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::successor_count(sblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"sblock->PredecessorAt(0)".as_ptr(),
                &raw const start,
                &BasicBlock::predecessor_at(sblock, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherBasicBlock::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcher<tuple<*mut BasicBlock>>,
                1,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut BasicBlock>>>(
                    elements_are_3::<*mut BasicBlock>(start),
                ),
                c"sblock->predecessors()".as_ptr(),
                BasicBlock::predecessors(sblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"eblock->PredecessorCount()".as_ptr(),
                &1,
                &BasicBlock::predecessor_count(eblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"eblock->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::successor_count(eblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"eblock->PredecessorAt(0)".as_ptr(),
                &raw const start,
                &BasicBlock::predecessor_at(eblock, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherBasicBlock::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcher<tuple<*mut BasicBlock>>,
                1,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut BasicBlock>>>(
                    elements_are_3::<*mut BasicBlock>(start),
                ),
                c"eblock->predecessors()".as_ptr(),
                BasicBlock::predecessors(eblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SCHEDULE_TEST_ADD_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_add_call_test_test_info() {
    *SCHEDULE_TEST_ADD_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScheduleTestAddCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    138,
                );
                t_2.live()
            },
            get_type_id_schedule_test(),
            SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                138,
            ),
            UniquePtrScheduleTestAddCallTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<ScheduleTestAddCallTest>>(TestFactoryImplVtable::<
                        ScheduleTestAddCallTest,
                    >::new_schedule_test_add_call_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScheduleTestAddCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScheduleTest::construct(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) = &raw const SCHEDULE_TEST_ADD_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScheduleTest::destroy(this as *mut ScheduleTest); }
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
        type_info: std::ptr::null(),
        slots: ScheduleTestAddCallTestVtable {
            destroy: ScheduleTestAddCallTest::destroy,
            delete: |p0| unsafe {
                ScheduleTestAddCallTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ScheduleTestAddCallTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestAddBranchTest {
    pub base: ScheduleTest,
}

impl ScheduleTestAddBranchTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let start = Schedule::start(schedule);
        let branch = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            BRANCH_OPERATOR.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let tblock = Schedule::new_basic_block(schedule);
        let fblock = Schedule::new_basic_block(schedule);
        Schedule::add_branch(schedule, start, branch, tblock, fblock);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"schedule.block(branch)".as_ptr(),
                &raw const start,
                &Schedule::block(schedule, branch),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"start->PredecessorCount()".as_ptr(),
                &0,
                &BasicBlock::predecessor_count(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"start->SuccessorCount()".as_ptr(),
                &2,
                &BasicBlock::successor_count(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"tblock".as_ptr(),
                c"start->SuccessorAt(0)".as_ptr(),
                &raw const tblock,
                &BasicBlock::successor_at(start, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"fblock".as_ptr(),
                c"start->SuccessorAt(1)".as_ptr(),
                &raw const fblock,
                &BasicBlock::successor_at(start, 1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherBasicBlock>::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcherBasicBlock,
                2,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherBasicBlock>(
                    elements_are::<*mut BasicBlock>(tblock, fblock),
                ),
                c"start->successors()".as_ptr(),
                BasicBlock::successors(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"tblock->PredecessorCount()".as_ptr(),
                &1,
                &BasicBlock::predecessor_count(tblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"tblock->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::successor_count(tblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"tblock->PredecessorAt(0)".as_ptr(),
                &raw const start,
                &BasicBlock::predecessor_at(tblock, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherBasicBlock::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcher<tuple<*mut BasicBlock>>,
                1,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut BasicBlock>>>(
                    elements_are_3::<*mut BasicBlock>(start),
                ),
                c"tblock->predecessors()".as_ptr(),
                BasicBlock::predecessors(tblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"fblock->PredecessorCount()".as_ptr(),
                &1,
                &BasicBlock::predecessor_count(fblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"fblock->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::successor_count(fblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"fblock->PredecessorAt(0)".as_ptr(),
                &raw const start,
                &BasicBlock::predecessor_at(fblock, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherBasicBlock::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcher<tuple<*mut BasicBlock>>,
                1,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut BasicBlock>>>(
                    elements_are_3::<*mut BasicBlock>(start),
                ),
                c"fblock->predecessors()".as_ptr(),
                BasicBlock::predecessors(fblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SCHEDULE_TEST_ADD_BRANCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_add_branch_test_test_info() {
    *SCHEDULE_TEST_ADD_BRANCH_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrScheduleTestAddBranchTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"AddBranch".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        167,
                    );
                    t_2.live()
                },
                get_type_id_schedule_test(),
                SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                    167,
                ),
                SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                    167,
                ),
                UniquePtrScheduleTestAddBranchTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<ScheduleTestAddBranchTest>>(
                        TestFactoryImplVtable::<ScheduleTestAddBranchTest>::new_schedule_test_add_branch_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ScheduleTestAddBranchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScheduleTest::construct(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULE_TEST_ADD_BRANCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScheduleTest::destroy(this as *mut ScheduleTest); }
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
        type_info: std::ptr::null(),
        slots: ScheduleTestAddBranchTestVtable {
            destroy: ScheduleTestAddBranchTest::destroy,
            delete: |p0| unsafe {
                ScheduleTestAddBranchTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ScheduleTestAddBranchTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestAddReturnTest {
    pub base: ScheduleTest,
}

impl ScheduleTestAddReturnTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let start = Schedule::start(schedule);
        let end = Schedule::end(schedule);
        let node = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            DUMMY_OPERATOR.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        Schedule::add_return(schedule, start, node);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"start->PredecessorCount()".as_ptr(),
                &0,
                &BasicBlock::predecessor_count(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"start->SuccessorCount()".as_ptr(),
                &1,
                &BasicBlock::successor_count(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"start->SuccessorAt(0)".as_ptr(),
                &raw const end,
                &BasicBlock::successor_at(start, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherBasicBlock::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcher<tuple<*mut BasicBlock>>,
                1,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut BasicBlock>>>(
                    elements_are_3::<*mut BasicBlock>(end),
                ),
                c"start->successors()".as_ptr(),
                BasicBlock::successors(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SCHEDULE_TEST_ADD_RETURN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_add_return_test_test_info() {
    *SCHEDULE_TEST_ADD_RETURN_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrScheduleTestAddReturnTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"AddReturn".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        196,
                    );
                    t_2.live()
                },
                get_type_id_schedule_test(),
                SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                    196,
                ),
                SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                    196,
                ),
                UniquePtrScheduleTestAddReturnTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<ScheduleTestAddReturnTest>>(
                        TestFactoryImplVtable::<ScheduleTestAddReturnTest>::new_schedule_test_add_return_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ScheduleTestAddReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScheduleTest::construct(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULE_TEST_ADD_RETURN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScheduleTest::destroy(this as *mut ScheduleTest); }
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
        type_info: std::ptr::null(),
        slots: ScheduleTestAddReturnTestVtable {
            destroy: ScheduleTestAddReturnTest::destroy,
            delete: |p0| unsafe {
                ScheduleTestAddReturnTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ScheduleTestAddReturnTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTestInsertBranchTest {
    pub base: ScheduleTest,
}

impl ScheduleTestInsertBranchTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            schedule = Schedule::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                0
            )
        );
        let start = Schedule::start(schedule);
        let end = Schedule::end(schedule);
        let node = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            DUMMY_OPERATOR.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let branch = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            BRANCH_OPERATOR.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let tblock = Schedule::new_basic_block(schedule);
        let fblock = Schedule::new_basic_block(schedule);
        let mblock = Schedule::new_basic_block(schedule);
        Schedule::add_return(schedule, start, node);
        Schedule::add_goto(schedule, tblock, mblock);
        Schedule::add_goto(schedule, fblock, mblock);
        Schedule::insert_branch(schedule, start, mblock, branch, tblock, fblock);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"start->PredecessorCount()".as_ptr(),
                &0,
                &BasicBlock::predecessor_count(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"start->SuccessorCount()".as_ptr(),
                &2,
                &BasicBlock::successor_count(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"tblock".as_ptr(),
                c"start->SuccessorAt(0)".as_ptr(),
                &raw const tblock,
                &BasicBlock::successor_at(start, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"fblock".as_ptr(),
                c"start->SuccessorAt(1)".as_ptr(),
                &raw const fblock,
                &BasicBlock::successor_at(start, 1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherBasicBlock>::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcherBasicBlock,
                2,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherBasicBlock>(
                    elements_are::<*mut BasicBlock>(tblock, fblock),
                ),
                c"start->successors()".as_ptr(),
                BasicBlock::successors(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"mblock->PredecessorCount()".as_ptr(),
                &2,
                &BasicBlock::predecessor_count(mblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"mblock->SuccessorCount()".as_ptr(),
                &1,
                &BasicBlock::successor_count(mblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"mblock->SuccessorAt(0)".as_ptr(),
                &raw const end,
                &BasicBlock::successor_at(mblock, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherBasicBlock>::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcherBasicBlock,
                2,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherBasicBlock>(
                    elements_are::<*mut BasicBlock>(tblock, fblock),
                ),
                c"mblock->predecessors()".as_ptr(),
                BasicBlock::predecessors(mblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherBasicBlock::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcher<tuple<*mut BasicBlock>>,
                1,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut BasicBlock>>>(
                    elements_are_3::<*mut BasicBlock>(end),
                ),
                c"mblock->successors()".as_ptr(),
                BasicBlock::successors(mblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"end->PredecessorCount()".as_ptr(),
                &1,
                &BasicBlock::predecessor_count(end),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"end->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::successor_count(end),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BasicBlock, *mut BasicBlock>(
                &raw mut gtest_ar,
                c"mblock".as_ptr(),
                c"end->PredecessorAt(0)".as_ptr(),
                &raw const mblock,
                &BasicBlock::predecessor_at(end, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherBasicBlock::call::<
                ZoneVector<*mut BasicBlock>,
                ElementsAreMatcher<tuple<*mut BasicBlock>>,
                1,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut BasicBlock>>>(
                    elements_are_3::<*mut BasicBlock>(mblock),
                ),
                c"end->predecessors()".as_ptr(),
                BasicBlock::predecessors(end),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SCHEDULE_TEST_INSERT_BRANCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_schedule_test_insert_branch_test_test_info() {
    *SCHEDULE_TEST_INSERT_BRANCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScheduleTestInsertBranchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InsertBranch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            get_type_id_schedule_test(),
            SuiteApiResolver::<ScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<ScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                211,
            ),
            UniquePtrScheduleTestInsertBranchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScheduleTestInsertBranchTest>>(
                    TestFactoryImplVtable::<ScheduleTestInsertBranchTest>::new_schedule_test_insert_branch_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScheduleTestInsertBranchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScheduleTest::construct(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) =
            &raw const SCHEDULE_TEST_INSERT_BRANCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScheduleTest::destroy(this as *mut ScheduleTest); }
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
        type_info: std::ptr::null(),
        slots: ScheduleTestInsertBranchTestVtable {
            destroy: ScheduleTestInsertBranchTest::destroy,
            delete: |p0| unsafe {
                ScheduleTestInsertBranchTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ScheduleTestInsertBranchTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
