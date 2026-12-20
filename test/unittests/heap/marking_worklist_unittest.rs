// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/marking-worklist-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrCppMarkingState, UniquePtrMarkingWorklistTestContextWorklistCrossTaskTest,
    UniquePtrMarkingWorklistTestContextWorklistsEmptyTest, UniquePtrMarkingWorklistTestContextWorklistsPushPopTest,
    UniquePtrMarkingWorklistTestMergeOnHoldTest, UniquePtrMarkingWorklistTestPushPopOnHoldTest,
    UniquePtrMarkingWorklistTestPushPopTest, UniquePtrMarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest, allocator,
    make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorElementOfImplCorpusTypeAllocator;
use crate::src::common::globals::PtrComprCageBase;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestPushPopTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MarkingWorklistTestPushPopTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(holder = MarkingWorklists::construct());
        rt::object!(
            worklists = MarkingWorklistsLocal::construct(
                holder,
                UniquePtrCppMarkingState::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            )
        );
        let pushed_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
                RootIndex::FirstStrongRoot,
            )
            .load_with_cage_base(PtrComprCageBase::from_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
        );
        MarkingWorklistsLocal::push(worklists, pushed_object);
        let mut popped_object = TaggedHeapObject::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingWorklistsLocal::pop(
                        worklists,
                        &raw mut popped_object
                    )),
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
                            __data: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        31,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.Pop(&popped_object)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedHeapObject, TaggedHeapObject>(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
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
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        32,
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
        rt::temp!(t_4, UniquePtrMarkingWorklistTestPushPopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PushPop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                21,
            ),
            UniquePtrMarkingWorklistTestPushPopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingWorklistTestPushPopTest>>(
                    TestFactoryImplVtable::<MarkingWorklistTestPushPopTest>::new_marking_worklist_test_push_pop_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTestPushPopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MARKING_WORKLIST_TEST_PUSH_POP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestPushPopTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestPushPopTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestPushPopTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestPushPopTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestPushPopTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestPushPopTest),
    pub setup: unsafe fn(*mut MarkingWorklistTestPushPopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_PUSH_POP_TEST_VTABLE: rt::Const<(rt::VTable<MarkingWorklistTestPushPopTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkingWorklistTestPushPopTestVtable {
            destroy: MarkingWorklistTestPushPopTest::destroy,
            delete: |p0| unsafe {
                MarkingWorklistTestPushPopTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MarkingWorklistTestPushPopTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestPushPopOnHoldTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MarkingWorklistTestPushPopOnHoldTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(holder = MarkingWorklists::construct());
        rt::object!(
            worklists = MarkingWorklistsLocal::construct(
                holder,
                UniquePtrCppMarkingState::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            )
        );
        let pushed_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
                RootIndex::FirstStrongRoot,
            )
            .load_with_cage_base(PtrComprCageBase::from_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
        );
        MarkingWorklistsLocal::push_on_hold(worklists, pushed_object);
        let mut popped_object = TaggedHeapObject::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingWorklistsLocal::pop_on_hold(
                        worklists,
                        &raw mut popped_object
                    )),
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
                            __data: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.PopOnHold(&popped_object)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedHeapObject, TaggedHeapObject>(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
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
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MARKING_WORKLIST_TEST_PUSH_POP_ON_HOLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marking_worklist_test_push_pop_on_hold_test_test_info() {
    *MARKING_WORKLIST_TEST_PUSH_POP_ON_HOLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingWorklistTestPushPopOnHoldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PushPopOnHold".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrMarkingWorklistTestPushPopOnHoldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingWorklistTestPushPopOnHoldTest>>(TestFactoryImplVtable::<MarkingWorklistTestPushPopOnHoldTest>::new_marking_worklist_test_push_pop_on_hold_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTestPushPopOnHoldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MARKING_WORKLIST_TEST_PUSH_POP_ON_HOLD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestPushPopOnHoldTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestPushPopOnHoldTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestPushPopOnHoldTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestPushPopOnHoldTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestPushPopOnHoldTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestPushPopOnHoldTest),
    pub setup: unsafe fn(*mut MarkingWorklistTestPushPopOnHoldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_PUSH_POP_ON_HOLD_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTestPushPopOnHoldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingWorklistTestPushPopOnHoldTestVtable {
        destroy: MarkingWorklistTestPushPopOnHoldTest::destroy,
        delete: |p0| unsafe {
            MarkingWorklistTestPushPopOnHoldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingWorklistTestPushPopOnHoldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestMergeOnHoldTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MarkingWorklistTestMergeOnHoldTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(holder = MarkingWorklists::construct());
        rt::object!(
            main_worklists = MarkingWorklistsLocal::construct(
                holder,
                UniquePtrCppMarkingState::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            )
        );
        rt::object!(
            worker_worklists = MarkingWorklistsLocal::construct(
                holder,
                UniquePtrCppMarkingState::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            )
        );
        let pushed_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
                RootIndex::FirstStrongRoot,
            )
            .load_with_cage_base(PtrComprCageBase::from_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
        );
        MarkingWorklistsLocal::push_on_hold(worker_worklists, pushed_object);
        MarkingWorklistsLocal::publish(worker_worklists);
        MarkingWorklistsLocal::merge_on_hold(main_worklists);
        let mut popped_object = TaggedHeapObject::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingWorklistsLocal::pop(
                        main_worklists,
                        &raw mut popped_object
                    )),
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
                            __data: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        62,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"main_worklists.Pop(&popped_object)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedHeapObject, TaggedHeapObject>(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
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
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MARKING_WORKLIST_TEST_MERGE_ON_HOLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marking_worklist_test_merge_on_hold_test_test_info() {
    *MARKING_WORKLIST_TEST_MERGE_ON_HOLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingWorklistTestMergeOnHoldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeOnHold".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                49,
            ),
            UniquePtrMarkingWorklistTestMergeOnHoldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingWorklistTestMergeOnHoldTest>>(TestFactoryImplVtable::<MarkingWorklistTestMergeOnHoldTest>::new_marking_worklist_test_merge_on_hold_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTestMergeOnHoldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MARKING_WORKLIST_TEST_MERGE_ON_HOLD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestMergeOnHoldTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestMergeOnHoldTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestMergeOnHoldTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestMergeOnHoldTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestMergeOnHoldTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestMergeOnHoldTest),
    pub setup: unsafe fn(*mut MarkingWorklistTestMergeOnHoldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_MERGE_ON_HOLD_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTestMergeOnHoldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingWorklistTestMergeOnHoldTestVtable {
        destroy: MarkingWorklistTestMergeOnHoldTest::destroy,
        delete: |p0| unsafe {
            MarkingWorklistTestMergeOnHoldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingWorklistTestMergeOnHoldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(holder = MarkingWorklists::construct());
        rt::object!(
            main_worklists = MarkingWorklistsLocal::construct(
                holder,
                UniquePtrCppMarkingState::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            )
        );
        rt::object!(
            worker_worklists = MarkingWorklistsLocal::construct(
                holder,
                UniquePtrCppMarkingState::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            )
        );
        let pushed_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
                RootIndex::FirstStrongRoot,
            )
            .load_with_cage_base(PtrComprCageBase::from_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
        );
        MarkingWorklistsLocal::push(main_worklists, pushed_object);
        MarkingWorklistsLocal::share_work(main_worklists);
        let mut popped_object = TaggedHeapObject::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingWorklistsLocal::pop(
                        worker_worklists,
                        &raw mut popped_object
                    )),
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
                            __data: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        78,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worker_worklists.Pop(&popped_object)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedHeapObject, TaggedHeapObject>(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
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
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MARKING_WORKLIST_TEST_SHARE_WORK_IF_GLOBAL_POOL_IS_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_worklist_test_share_work_if_global_pool_is_empty_test_test_info() {
    *MARKING_WORKLIST_TEST_SHARE_WORK_IF_GLOBAL_POOL_IS_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ShareWorkIfGlobalPoolIsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                66,
            ),
            UniquePtrMarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest>>(TestFactoryImplVtable::<MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest>::new_marking_worklist_test_share_work_if_global_pool_is_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MARKING_WORKLIST_TEST_SHARE_WORK_IF_GLOBAL_POOL_IS_EMPTY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest),
    pub setup:
        unsafe fn(*mut MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_SHARE_WORK_IF_GLOBAL_POOL_IS_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTestVtable {
        destroy: MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest::destroy,
        delete: |p0| unsafe {
            MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestContextWorklistsPushPopTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MarkingWorklistTestContextWorklistsPushPopTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context: usize = 0xabcdef;
        rt::object!(holder = MarkingWorklists::construct());
        {
            let mut t = rt::room!([usize; 1]);
            rt::temp!(t_2, VectorElementOfImplCorpusTypeAllocator);
            VectorElementOfImplCorpusTypeAllocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<usize> {
                    __begin: {
                        t = [context];
                        &raw const t
                    } as *const usize,
                    __size: 1,
                },
            );
            MarkingWorklists::create_context_worklists(holder, t_2.live());
        }
        rt::object!(
            worklists = MarkingWorklistsLocal::construct(
                holder,
                UniquePtrCppMarkingState::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            )
        );
        let pushed_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
                RootIndex::FirstStrongRoot,
            )
            .load_with_cage_base(PtrComprCageBase::from_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
        );
        MarkingWorklistsLocal::switch_to_context(worklists, context);
        MarkingWorklistsLocal::push(worklists, pushed_object);
        MarkingWorklistsLocal::switch_to_shared_for_testing(worklists);
        let mut popped_object = TaggedHeapObject::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingWorklistsLocal::pop(
                        worklists,
                        &raw mut popped_object
                    )),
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
                            __data: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.Pop(&popped_object)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedHeapObject, TaggedHeapObject>(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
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
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MarkingWorklists::release_context_worklists(holder);
    }
}

pub static MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_PUSH_POP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_worklist_test_context_worklists_push_pop_test_test_info() {
    *MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_PUSH_POP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingWorklistTestContextWorklistsPushPopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ContextWorklistsPushPop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                82,
            ),
            UniquePtrMarkingWorklistTestContextWorklistsPushPopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingWorklistTestContextWorklistsPushPopTest>>(TestFactoryImplVtable::<MarkingWorklistTestContextWorklistsPushPopTest>::new_marking_worklist_test_context_worklists_push_pop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTestContextWorklistsPushPopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_PUSH_POP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestContextWorklistsPushPopTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestContextWorklistsPushPopTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestContextWorklistsPushPopTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestContextWorklistsPushPopTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestContextWorklistsPushPopTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestContextWorklistsPushPopTest),
    pub setup: unsafe fn(*mut MarkingWorklistTestContextWorklistsPushPopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_PUSH_POP_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTestContextWorklistsPushPopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingWorklistTestContextWorklistsPushPopTestVtable {
        destroy: MarkingWorklistTestContextWorklistsPushPopTest::destroy,
        delete: |p0| unsafe {
            MarkingWorklistTestContextWorklistsPushPopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingWorklistTestContextWorklistsPushPopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestContextWorklistsEmptyTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MarkingWorklistTestContextWorklistsEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context: usize = 0xabcdef;
        rt::object!(holder = MarkingWorklists::construct());
        {
            let mut t = rt::room!([usize; 1]);
            rt::temp!(t_2, VectorElementOfImplCorpusTypeAllocator);
            VectorElementOfImplCorpusTypeAllocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<usize> {
                    __begin: {
                        t = [context];
                        &raw const t
                    } as *const usize,
                    __size: 1,
                },
            );
            MarkingWorklists::create_context_worklists(holder, t_2.live());
        }
        rt::object!(
            worklists = MarkingWorklistsLocal::construct(
                holder,
                UniquePtrCppMarkingState::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            )
        );
        let pushed_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
                RootIndex::FirstStrongRoot,
            )
            .load_with_cage_base(PtrComprCageBase::from_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
        );
        MarkingWorklistsLocal::switch_to_context(worklists, context);
        MarkingWorklistsLocal::push(worklists, pushed_object);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingWorklistsLocal::is_empty(worklists)),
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
                            __data: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        113,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.IsEmpty()".as_ptr(),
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
        MarkingWorklistsLocal::switch_to_shared_for_testing(worklists);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingWorklistsLocal::is_empty(worklists)),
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
                            __data: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        115,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.IsEmpty()".as_ptr(),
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
        let mut popped_object = TaggedHeapObject::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingWorklistsLocal::pop(
                        worklists,
                        &raw mut popped_object
                    )),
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
                            __data: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.Pop(&popped_object)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedHeapObject, TaggedHeapObject>(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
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
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        118,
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
                    assertion_result: AssertionResult::from_bool(MarkingWorklistsLocal::is_empty(worklists)),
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
                            __data: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        119,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.IsEmpty()".as_ptr(),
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
        MarkingWorklists::release_context_worklists(holder);
    }
}

pub static MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marking_worklist_test_context_worklists_empty_test_test_info() {
    *MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingWorklistTestContextWorklistsEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ContextWorklistsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrMarkingWorklistTestContextWorklistsEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingWorklistTestContextWorklistsEmptyTest>>(TestFactoryImplVtable::<MarkingWorklistTestContextWorklistsEmptyTest>::new_marking_worklist_test_context_worklists_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTestContextWorklistsEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestContextWorklistsEmptyTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestContextWorklistsEmptyTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestContextWorklistsEmptyTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestContextWorklistsEmptyTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestContextWorklistsEmptyTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestContextWorklistsEmptyTest),
    pub setup: unsafe fn(*mut MarkingWorklistTestContextWorklistsEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTestContextWorklistsEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingWorklistTestContextWorklistsEmptyTestVtable {
        destroy: MarkingWorklistTestContextWorklistsEmptyTest::destroy,
        delete: |p0| unsafe {
            MarkingWorklistTestContextWorklistsEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingWorklistTestContextWorklistsEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestContextWorklistCrossTaskTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MarkingWorklistTestContextWorklistCrossTaskTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context1: usize = 0x1abcdef;
        let context2: usize = 0x2abcdef;
        rt::object!(holder = MarkingWorklists::construct());
        {
            let mut t = rt::room!([usize; 2]);
            rt::temp!(t_2, VectorElementOfImplCorpusTypeAllocator);
            VectorElementOfImplCorpusTypeAllocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<usize> {
                    __begin: {
                        t = [context1, context2];
                        &raw const t
                    } as *const usize,
                    __size: 2,
                },
            );
            MarkingWorklists::create_context_worklists(holder, t_2.live());
        }
        rt::object!(
            main_worklists = MarkingWorklistsLocal::construct(
                holder,
                UniquePtrCppMarkingState::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            )
        );
        rt::object!(
            worker_worklists = MarkingWorklistsLocal::construct(
                holder,
                UniquePtrCppMarkingState::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            )
        );
        let pushed_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
                RootIndex::FirstStrongRoot,
            )
            .load_with_cage_base(PtrComprCageBase::from_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
        );
        MarkingWorklistsLocal::switch_to_context(main_worklists, context1);
        MarkingWorklistsLocal::push(main_worklists, pushed_object);
        MarkingWorklistsLocal::share_work(main_worklists);
        MarkingWorklistsLocal::switch_to_context(worker_worklists, context2);
        let mut popped_object = TaggedHeapObject::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingWorklistsLocal::pop(
                        worker_worklists,
                        &raw mut popped_object
                    )),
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
                            __data: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worker_worklists.Pop(&popped_object)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedHeapObject, TaggedHeapObject>(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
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
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"context1".as_ptr(),
                c"worker_worklists.Context()".as_ptr(),
                &raw const context1,
                &MarkingWorklistsLocal::context(worker_worklists),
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
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MarkingWorklists::release_context_worklists(holder);
    }
}

pub static MARKING_WORKLIST_TEST_CONTEXT_WORKLIST_CROSS_TASK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_worklist_test_context_worklist_cross_task_test_test_info() {
    *MARKING_WORKLIST_TEST_CONTEXT_WORKLIST_CROSS_TASK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingWorklistTestContextWorklistCrossTaskTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ContextWorklistCrossTask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    123,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                123,
            ),
            UniquePtrMarkingWorklistTestContextWorklistCrossTaskTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingWorklistTestContextWorklistCrossTaskTest>>(TestFactoryImplVtable::<MarkingWorklistTestContextWorklistCrossTaskTest>::new_marking_worklist_test_context_worklist_cross_task_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTestContextWorklistCrossTaskTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MARKING_WORKLIST_TEST_CONTEXT_WORKLIST_CROSS_TASK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestContextWorklistCrossTaskTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestContextWorklistCrossTaskTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestContextWorklistCrossTaskTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestContextWorklistCrossTaskTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestContextWorklistCrossTaskTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestContextWorklistCrossTaskTest),
    pub setup: unsafe fn(*mut MarkingWorklistTestContextWorklistCrossTaskTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_CONTEXT_WORKLIST_CROSS_TASK_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTestContextWorklistCrossTaskTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingWorklistTestContextWorklistCrossTaskTestVtable {
        destroy: MarkingWorklistTestContextWorklistCrossTaskTest::destroy,
        delete: |p0| unsafe {
            MarkingWorklistTestContextWorklistCrossTaskTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingWorklistTestContextWorklistCrossTaskTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
