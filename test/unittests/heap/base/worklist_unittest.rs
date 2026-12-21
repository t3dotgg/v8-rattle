// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/worklist-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrFn, UniquePtrWorkListTestClearTest, UniquePtrWorkListTestCreateEmptyTest,
    UniquePtrWorkListTestFlushToGlobalPopSegmentTest, UniquePtrWorkListTestFlushToGlobalPushSegmentTest,
    UniquePtrWorkListTestGlobalUpdateNullTest, UniquePtrWorkListTestGlobalUpdateTest,
    UniquePtrWorkListTestLocalClearTest, UniquePtrWorkListTestLocalPushPopTest,
    UniquePtrWorkListTestLocalPushStaysPrivateTest, UniquePtrWorkListTestMergeGlobalPoolTest,
    UniquePtrWorkListTestMultipleSegmentsStolenTest, UniquePtrWorkListTestPushNewestPopNewestTest,
    UniquePtrWorkListTestPushNewestPublishesOldestTest, UniquePtrWorkListTestSegmentClearTest,
    UniquePtrWorkListTestSegmentCreateTest, UniquePtrWorkListTestSegmentIsEmptyTest,
    UniquePtrWorkListTestSegmentIsFullTest, UniquePtrWorkListTestSegmentPushPopTest,
    UniquePtrWorkListTestSegmentPushTest, UniquePtrWorkListTestSegmentUpdateFalseTest,
    UniquePtrWorkListTestSegmentUpdateTest, UniquePtrWorkListTestShareOldestSegmentTest,
    UniquePtrWorkListTestShareOldestTest, UniquePtrWorkListTestSingleSegmentStealTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::heap::base::worklist::{SegmentBase, TestWorklist, WorklistLocal, WorklistSegment};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_some_object;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_6,
    expect_false, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SomeObject {
    pub _empty: u8,
}

pub const MIN_SEGMENT_SIZE: usize = 64;

pub unsafe fn create_temporary_segment(min_segment_size: usize) -> UniquePtrFn {
    UniquePtrFn::with_ptr_move(
        WorklistSegment::<Ptr<SomeObject>, 64>::create(min_segment_size as u16),
        Some(|s: *mut WorklistSegment<Ptr<SomeObject>, 64>| {
            let s = Ptr::new(s);
            WorklistSegment::delete(s);
        }),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentCreateTest {
    pub base: Test,
}

rt::derives!(WorkListTestSegmentCreateTest, base: Test);

impl WorkListTestSegmentCreateTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        expect_true!(
            segment.arrow_worklist_segment().base.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"segment->IsEmpty()",
            29
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut segment.arrow_worklist_segment().base.size()),
            u32,
            usize,
            c"0u",
            c"segment->Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            30
        );
        expect_false_2!(
            segment.arrow_worklist_segment().base.is_full(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"segment->IsFull()",
            31
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SegmentCreate".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    27,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                27,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                27,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestSegmentCreateTest>(
                    TestFactoryImpl::<WorkListTestSegmentCreateTest>::new_work_list_test_segment_create_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestSegmentCreateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_SEGMENT_CREATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentCreateTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentCreateTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentCreateTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentCreateTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentCreateTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentCreateTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentCreateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_CREATE_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentCreateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestSegmentCreateTestVtable {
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
pub struct WorkListTestSegmentPushTest {
    pub base: Test,
}

rt::derives!(WorkListTestSegmentPushTest, base: Test);

impl WorkListTestSegmentPushTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut segment.arrow_worklist_segment().base.size()),
            u32,
            usize,
            c"0u",
            c"segment->Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            36
        );
        segment.arrow_worklist_segment().push(Ptr::null());
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut segment.arrow_worklist_segment().base.size()),
            u32,
            usize,
            c"1u",
            c"segment->Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            38
        );
    }
}

pub static WORK_LIST_TEST_SEGMENT_PUSH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_push_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_PUSH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SegmentPush".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    34,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                34,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                34,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestSegmentPushTest>(
                    TestFactoryImpl::<WorkListTestSegmentPushTest>::new_work_list_test_segment_push_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestSegmentPushTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_SEGMENT_PUSH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentPushTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentPushTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentPushTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentPushTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentPushTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentPushTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentPushTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_PUSH_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentPushTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestSegmentPushTestVtable {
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
pub struct WorkListTestSegmentPushPopTest {
    pub base: Test,
}

rt::derives!(WorkListTestSegmentPushPopTest, base: Test);

impl WorkListTestSegmentPushPopTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        segment.arrow_worklist_segment().push(Ptr::null());
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut segment.arrow_worklist_segment().base.size()),
            u32,
            usize,
            c"1u",
            c"segment->Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            44
        );
        let mut dummy = rt::room!(SomeObject);
        let mut object = dummy.p();
        segment.arrow_worklist_segment().pop(object.p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut segment.arrow_worklist_segment().base.size()),
            u32,
            usize,
            c"0u",
            c"segment->Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            48
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<SomeObject>(c"nullptr".p(), c"object".p(), Ptr::null(), object));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                    49,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WORK_LIST_TEST_SEGMENT_PUSH_POP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_push_pop_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_PUSH_POP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SegmentPushPop".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    41,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                41,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                41,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestSegmentPushPopTest>(
                    TestFactoryImpl::<WorkListTestSegmentPushPopTest>::new_work_list_test_segment_push_pop_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestSegmentPushPopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_SEGMENT_PUSH_POP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentPushPopTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentPushPopTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentPushPopTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentPushPopTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentPushPopTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentPushPopTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentPushPopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_PUSH_POP_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentPushPopTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestSegmentPushPopTestVtable {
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
pub struct WorkListTestSegmentIsEmptyTest {
    pub base: Test,
}

rt::derives!(WorkListTestSegmentIsEmptyTest, base: Test);

impl WorkListTestSegmentIsEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        expect_true!(
            segment.arrow_worklist_segment().base.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"segment->IsEmpty()",
            54
        );
        segment.arrow_worklist_segment().push(Ptr::null());
        expect_false_2!(
            segment.arrow_worklist_segment().base.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"segment->IsEmpty()",
            56
        );
    }
}

pub static WORK_LIST_TEST_SEGMENT_IS_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_is_empty_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_IS_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SegmentIsEmpty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    52,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                52,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                52,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestSegmentIsEmptyTest>(
                    TestFactoryImpl::<WorkListTestSegmentIsEmptyTest>::new_work_list_test_segment_is_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestSegmentIsEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_SEGMENT_IS_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentIsEmptyTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentIsEmptyTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentIsEmptyTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentIsEmptyTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentIsEmptyTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentIsEmptyTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentIsEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_IS_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentIsEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestSegmentIsEmptyTestVtable {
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
pub struct WorkListTestSegmentIsFullTest {
    pub base: Test,
}

rt::derives!(WorkListTestSegmentIsFullTest, base: Test);

impl WorkListTestSegmentIsFullTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        expect_false!(
            segment.arrow_worklist_segment().base.is_full(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"segment->IsFull()",
            61
        );
        let mut i: usize = 0;
        while i < segment.arrow_worklist_segment().base.capacity() {
            segment.arrow_worklist_segment().push(Ptr::null());
            i += 1;
        }
        expect_true_2!(
            segment.arrow_worklist_segment().base.is_full(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"segment->IsFull()",
            65
        );
    }
}

pub static WORK_LIST_TEST_SEGMENT_IS_FULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_is_full_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_IS_FULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SegmentIsFull".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    59,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                59,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                59,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestSegmentIsFullTest>(
                    TestFactoryImpl::<WorkListTestSegmentIsFullTest>::new_work_list_test_segment_is_full_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestSegmentIsFullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_SEGMENT_IS_FULL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentIsFullTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentIsFullTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentIsFullTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentIsFullTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentIsFullTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentIsFullTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentIsFullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_IS_FULL_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentIsFullTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestSegmentIsFullTestVtable {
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
pub struct WorkListTestSegmentClearTest {
    pub base: Test,
}

rt::derives!(WorkListTestSegmentClearTest, base: Test);

impl WorkListTestSegmentClearTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        segment.arrow_worklist_segment().push(Ptr::null());
        expect_false!(
            segment.arrow_worklist_segment().base.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"segment->IsEmpty()",
            71
        );
        SegmentBase::clear(&segment);
        expect_true!(
            segment.arrow_worklist_segment().base.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"segment->IsEmpty()",
            73
        );
        let mut i: usize = 0;
        while i < segment.arrow_worklist_segment().base.capacity() {
            segment.arrow_worklist_segment().push(Ptr::null());
            i += 1;
        }
    }
}

pub static WORK_LIST_TEST_SEGMENT_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_clear_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SegmentClear".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    68,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                68,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                68,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestSegmentClearTest>(
                    TestFactoryImpl::<WorkListTestSegmentClearTest>::new_work_list_test_segment_clear_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestSegmentClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_SEGMENT_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentClearTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentClearTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentClearTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentClearTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentClearTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentClearTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestSegmentClearTestVtable {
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
pub struct WorkListTestSegmentUpdateFalseTest {
    pub base: Test,
}

rt::derives!(WorkListTestSegmentUpdateFalseTest, base: Test);

impl WorkListTestSegmentUpdateFalseTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        let mut object = Ptr::<SomeObject>::null();
        object = object.p().cast();
        segment.arrow_worklist_segment().push(object);
        segment.arrow_worklist_segment().update(|object: Ptr<SomeObject>, out: Ptr<Ptr<SomeObject>>| -> bool { false });
        expect_true_2!(
            segment.arrow_worklist_segment().base.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"segment->IsEmpty()",
            85
        );
    }
}

pub static WORK_LIST_TEST_SEGMENT_UPDATE_FALSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_update_false_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_UPDATE_FALSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SegmentUpdateFalse".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    79,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                79,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                79,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestSegmentUpdateFalseTest>(
                    TestFactoryImpl::<WorkListTestSegmentUpdateFalseTest>::new_work_list_test_segment_update_false_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestSegmentUpdateFalseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_SEGMENT_UPDATE_FALSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentUpdateFalseTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentUpdateFalseTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentUpdateFalseTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentUpdateFalseTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentUpdateFalseTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentUpdateFalseTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentUpdateFalseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_UPDATE_FALSE_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestSegmentUpdateFalseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkListTestSegmentUpdateFalseTestVtable {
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
pub struct WorkListTestSegmentUpdateTest {
    pub base: Test,
}

rt::derives!(WorkListTestSegmentUpdateTest, base: Test);

impl WorkListTestSegmentUpdateTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        let mut object_a = Ptr::<SomeObject>::null();
        object_a = object_a.p().cast();
        let mut object_b = Ptr::<SomeObject>::null();
        object_b = object_b.p().cast();
        segment.arrow_worklist_segment().push(object_a);
        segment.arrow_worklist_segment().update_2(move |object: Ptr<SomeObject>, out: Ptr<Ptr<SomeObject>>| -> bool {
            *out.m() = object_b;
            true
        });
        let mut object = Ptr::<SomeObject>::null();
        segment.arrow_worklist_segment().pop(object.p());
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"object".p(), c"objectB".p(), object.p(), object_b.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                    101,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WORK_LIST_TEST_SEGMENT_UPDATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_update_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_UPDATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SegmentUpdate".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    88,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                88,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                88,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestSegmentUpdateTest>(
                    TestFactoryImpl::<WorkListTestSegmentUpdateTest>::new_work_list_test_segment_update_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestSegmentUpdateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_SEGMENT_UPDATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentUpdateTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentUpdateTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentUpdateTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentUpdateTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentUpdateTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentUpdateTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentUpdateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_UPDATE_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentUpdateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestSegmentUpdateTestVtable {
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
pub struct WorkListTestCreateEmptyTest {
    pub base: Test,
}

rt::derives!(WorkListTestCreateEmptyTest, base: Test);

impl WorkListTestCreateEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local = WorklistLocal::new(worklist));
        expect_true!(
            worklist_local.is_local_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local.IsLocalEmpty()",
            107
        );
        expect_true_2!(
            worklist.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist.IsEmpty()",
            108
        );
    }
}

pub static WORK_LIST_TEST_CREATE_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_create_empty_test_test_info() {
    *WORK_LIST_TEST_CREATE_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CreateEmpty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    104,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                104,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                104,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestCreateEmptyTest>(
                    TestFactoryImpl::<WorkListTestCreateEmptyTest>::new_work_list_test_create_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestCreateEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_CREATE_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestCreateEmptyTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestCreateEmptyTest),
    pub delete: unsafe fn(*mut WorkListTestCreateEmptyTest),
    pub set_up: unsafe fn(*mut WorkListTestCreateEmptyTest),
    pub tear_down: unsafe fn(*mut WorkListTestCreateEmptyTest),
    pub test_body: unsafe fn(*mut WorkListTestCreateEmptyTest),
    pub setup: unsafe fn(*mut WorkListTestCreateEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_CREATE_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestCreateEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestCreateEmptyTestVtable {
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
pub struct WorkListTestLocalPushPopTest {
    pub base: Test,
}

rt::derives!(WorkListTestLocalPushPopTest, base: Test);

impl WorkListTestLocalPushPopTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local = WorklistLocal::new(worklist));
        let mut dummy = rt::room!(SomeObject);
        let mut retrieved: Ptr<SomeObject> = Ptr::null();
        worklist_local.push(dummy.p());
        expect_false!(
            worklist_local.is_local_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local.IsLocalEmpty()",
            117
        );
        expect_true!(
            worklist_local.pop(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local.Pop(&retrieved)",
            118
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"&dummy".p(), c"retrieved".p(), Ptr::to(&mut dummy.p()), retrieved.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                    119,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WORK_LIST_TEST_LOCAL_PUSH_POP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_local_push_pop_test_test_info() {
    *WORK_LIST_TEST_LOCAL_PUSH_POP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LocalPushPop".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    111,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                111,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                111,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestLocalPushPopTest>(
                    TestFactoryImpl::<WorkListTestLocalPushPopTest>::new_work_list_test_local_push_pop_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestLocalPushPopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_LOCAL_PUSH_POP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestLocalPushPopTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestLocalPushPopTest),
    pub delete: unsafe fn(*mut WorkListTestLocalPushPopTest),
    pub set_up: unsafe fn(*mut WorkListTestLocalPushPopTest),
    pub tear_down: unsafe fn(*mut WorkListTestLocalPushPopTest),
    pub test_body: unsafe fn(*mut WorkListTestLocalPushPopTest),
    pub setup: unsafe fn(*mut WorkListTestLocalPushPopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_LOCAL_PUSH_POP_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestLocalPushPopTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestLocalPushPopTestVtable {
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
pub struct WorkListTestLocalPushStaysPrivateTest {
    pub base: Test,
}

rt::derives!(WorkListTestLocalPushStaysPrivateTest, base: Test);

impl WorkListTestLocalPushStaysPrivateTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local1 = WorklistLocal::new(worklist));
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local2 = WorklistLocal::new(worklist));
        let mut dummy = rt::room!(SomeObject);
        let mut retrieved: Ptr<SomeObject> = Ptr::null();
        expect_true!(
            worklist.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist.IsEmpty()",
            128
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"0U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            129
        );
        worklist_local1.push(dummy.p());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"0U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            131
        );
        expect_false!(
            worklist_local2.pop(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local2.Pop(&retrieved)",
            132
        );
        expect_eq_6!(
            Ptr::null(),
            retrieved,
            SomeObject,
            c"retrieved",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            133
        );
        expect_true!(
            worklist_local1.pop(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local1.Pop(&retrieved)",
            134
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"&dummy".p(), c"retrieved".p(), Ptr::to(&mut dummy.p()), retrieved.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                        135,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"0U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            136
        );
    }
}

pub static WORK_LIST_TEST_LOCAL_PUSH_STAYS_PRIVATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_local_push_stays_private_test_test_info() {
    *WORK_LIST_TEST_LOCAL_PUSH_STAYS_PRIVATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0), c"LocalPushStaysPrivate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 122)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), 122), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), 122), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWorkListTestLocalPushStaysPrivateTest>(TestFactoryImpl::<WorkListTestLocalPushStaysPrivateTest>::new_work_list_test_local_push_stays_private_test())).0).release().cast())
    };
}

impl WorkListTestLocalPushStaysPrivateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_LOCAL_PUSH_STAYS_PRIVATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestLocalPushStaysPrivateTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestLocalPushStaysPrivateTest),
    pub delete: unsafe fn(*mut WorkListTestLocalPushStaysPrivateTest),
    pub set_up: unsafe fn(*mut WorkListTestLocalPushStaysPrivateTest),
    pub tear_down: unsafe fn(*mut WorkListTestLocalPushStaysPrivateTest),
    pub test_body: unsafe fn(*mut WorkListTestLocalPushStaysPrivateTest),
    pub setup: unsafe fn(*mut WorkListTestLocalPushStaysPrivateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_LOCAL_PUSH_STAYS_PRIVATE_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestLocalPushStaysPrivateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkListTestLocalPushStaysPrivateTestVtable {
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
pub struct WorkListTestLocalClearTest {
    pub base: Test,
}

rt::derives!(WorkListTestLocalClearTest, base: Test);

impl WorkListTestLocalClearTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local = WorklistLocal::new(worklist));
        let mut object = Ptr::<SomeObject>::null();
        object = object.p().cast();
        // Check push segment:
        expect_true!(
            worklist_local.is_local_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local.IsLocalEmpty()",
            145
        );
        worklist_local.push(object);
        expect_false!(
            worklist_local.is_local_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local.IsLocalEmpty()",
            147
        );
        worklist_local.clear();
        expect_true!(
            worklist_local.is_local_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local.IsLocalEmpty()",
            149
        );
        // Check pop segment:
        worklist_local.push(object);
        worklist_local.push(object);
        expect_false!(
            worklist_local.is_local_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local.IsLocalEmpty()",
            153
        );
        worklist_local.publish();
        expect_true!(
            worklist_local.is_local_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local.IsLocalEmpty()",
            155
        );
        let mut retrieved = Ptr::<SomeObject>::null();
        worklist_local.pop(retrieved.p());
        expect_false!(
            worklist_local.is_local_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local.IsLocalEmpty()",
            158
        );
        worklist_local.clear();
        expect_true_2!(
            worklist_local.is_local_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local.IsLocalEmpty()",
            160
        );
    }
}

pub static WORK_LIST_TEST_LOCAL_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_local_clear_test_test_info() {
    *WORK_LIST_TEST_LOCAL_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LocalClear".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    139,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                139,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                139,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestLocalClearTest>(
                    TestFactoryImpl::<WorkListTestLocalClearTest>::new_work_list_test_local_clear_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestLocalClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_LOCAL_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestLocalClearTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestLocalClearTest),
    pub delete: unsafe fn(*mut WorkListTestLocalClearTest),
    pub set_up: unsafe fn(*mut WorkListTestLocalClearTest),
    pub tear_down: unsafe fn(*mut WorkListTestLocalClearTest),
    pub test_body: unsafe fn(*mut WorkListTestLocalClearTest),
    pub setup: unsafe fn(*mut WorkListTestLocalClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_LOCAL_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestLocalClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestLocalClearTestVtable {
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
pub struct WorkListTestGlobalUpdateNullTest {
    pub base: Test,
}

rt::derives!(WorkListTestGlobalUpdateNullTest, base: Test);

impl WorkListTestGlobalUpdateNullTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local = WorklistLocal::new(worklist));
        let mut object = Ptr::<SomeObject>::null();
        object = object.p().cast();
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            worklist_local.push(object);
        }
        worklist_local.push(object);
        worklist_local.publish();
        worklist.update(|object: Ptr<SomeObject>, out: Ptr<Ptr<SomeObject>>| -> bool { false });
        expect_true!(
            worklist.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist.IsEmpty()",
            174
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"0U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            175
        );
    }
}

pub static WORK_LIST_TEST_GLOBAL_UPDATE_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_global_update_null_test_test_info() {
    *WORK_LIST_TEST_GLOBAL_UPDATE_NULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GlobalUpdateNull".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    163,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                163,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                163,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestGlobalUpdateNullTest>(
                    TestFactoryImpl::<WorkListTestGlobalUpdateNullTest>::new_work_list_test_global_update_null_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestGlobalUpdateNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_GLOBAL_UPDATE_NULL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestGlobalUpdateNullTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestGlobalUpdateNullTest),
    pub delete: unsafe fn(*mut WorkListTestGlobalUpdateNullTest),
    pub set_up: unsafe fn(*mut WorkListTestGlobalUpdateNullTest),
    pub tear_down: unsafe fn(*mut WorkListTestGlobalUpdateNullTest),
    pub test_body: unsafe fn(*mut WorkListTestGlobalUpdateNullTest),
    pub setup: unsafe fn(*mut WorkListTestGlobalUpdateNullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_GLOBAL_UPDATE_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestGlobalUpdateNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkListTestGlobalUpdateNullTestVtable {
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
pub struct WorkListTestGlobalUpdateTest {
    pub base: Test,
}

rt::derives!(WorkListTestGlobalUpdateTest, base: Test);

impl WorkListTestGlobalUpdateTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local = WorklistLocal::new(worklist));
        let mut object_a: Ptr<SomeObject> = Ptr::null();
        object_a = object_a.p().cast();
        let mut object_b: Ptr<SomeObject> = Ptr::null();
        object_b = object_b.p().cast();
        let mut object_c: Ptr<SomeObject> = Ptr::null();
        object_c = object_c.p().cast();
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            worklist_local.push(object_a);
        }
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            worklist_local.push(object_b);
        }
        worklist_local.push(object_a);
        worklist_local.publish();
        worklist.update_2(move |object: Ptr<SomeObject>, out: Ptr<Ptr<SomeObject>>| -> bool {
            if object != object_a {
                *out.m() = object_c;
                return true;
            }
            false
        });
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            let mut object = Ptr::<SomeObject>::null();
            expect_true!(
                worklist_local.pop(object.p()),
                c"../../test/unittests/heap/base/worklist-unittest.cc",
                c"worklist_local.Pop(&object)",
                204
            );
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"object".p(), c"objectC".p(), object.p(), object_c.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                        205,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static WORK_LIST_TEST_GLOBAL_UPDATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_global_update_test_test_info() {
    *WORK_LIST_TEST_GLOBAL_UPDATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GlobalUpdate".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    178,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                178,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                178,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestGlobalUpdateTest>(
                    TestFactoryImpl::<WorkListTestGlobalUpdateTest>::new_work_list_test_global_update_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestGlobalUpdateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_GLOBAL_UPDATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestGlobalUpdateTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestGlobalUpdateTest),
    pub delete: unsafe fn(*mut WorkListTestGlobalUpdateTest),
    pub set_up: unsafe fn(*mut WorkListTestGlobalUpdateTest),
    pub tear_down: unsafe fn(*mut WorkListTestGlobalUpdateTest),
    pub test_body: unsafe fn(*mut WorkListTestGlobalUpdateTest),
    pub setup: unsafe fn(*mut WorkListTestGlobalUpdateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_GLOBAL_UPDATE_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestGlobalUpdateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestGlobalUpdateTestVtable {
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
pub struct WorkListTestFlushToGlobalPushSegmentTest {
    pub base: Test,
}

rt::derives!(WorkListTestFlushToGlobalPushSegmentTest, base: Test);

impl WorkListTestFlushToGlobalPushSegmentTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local0 = WorklistLocal::new(worklist));
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local1 = WorklistLocal::new(worklist));
        let mut object: Ptr<SomeObject> = Ptr::null();
        let mut object_a: Ptr<SomeObject> = Ptr::null();
        object_a = object_a.p().cast();
        worklist_local0.push(object_a);
        worklist_local0.publish();
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"1U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            218
        );
        expect_true_2!(
            worklist_local1.pop(object.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local1.Pop(&object)",
            219
        );
    }
}

pub static WORK_LIST_TEST_FLUSH_TO_GLOBAL_PUSH_SEGMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_flush_to_global_push_segment_test_test_info() {
    *WORK_LIST_TEST_FLUSH_TO_GLOBAL_PUSH_SEGMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0), c"FlushToGlobalPushSegment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 209)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), 209), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), 209), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWorkListTestFlushToGlobalPushSegmentTest>(TestFactoryImpl::<WorkListTestFlushToGlobalPushSegmentTest>::new_work_list_test_flush_to_global_push_segment_test())).0).release().cast())
    };
}

impl WorkListTestFlushToGlobalPushSegmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_FLUSH_TO_GLOBAL_PUSH_SEGMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestFlushToGlobalPushSegmentTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestFlushToGlobalPushSegmentTest),
    pub delete: unsafe fn(*mut WorkListTestFlushToGlobalPushSegmentTest),
    pub set_up: unsafe fn(*mut WorkListTestFlushToGlobalPushSegmentTest),
    pub tear_down: unsafe fn(*mut WorkListTestFlushToGlobalPushSegmentTest),
    pub test_body: unsafe fn(*mut WorkListTestFlushToGlobalPushSegmentTest),
    pub setup: unsafe fn(*mut WorkListTestFlushToGlobalPushSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_FLUSH_TO_GLOBAL_PUSH_SEGMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestFlushToGlobalPushSegmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkListTestFlushToGlobalPushSegmentTestVtable {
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
pub struct WorkListTestFlushToGlobalPopSegmentTest {
    pub base: Test,
}

rt::derives!(WorkListTestFlushToGlobalPopSegmentTest, base: Test);

impl WorkListTestFlushToGlobalPopSegmentTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local0 = WorklistLocal::new(worklist));
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local1 = WorklistLocal::new(worklist));
        let mut object: Ptr<SomeObject> = Ptr::null();
        let mut object_a: Ptr<SomeObject> = Ptr::null();
        object_a = object_a.p().cast();
        worklist_local0.push(object_a);
        worklist_local0.push(object_a);
        worklist_local0.pop(object.p());
        worklist_local0.publish();
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"1U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            233
        );
        expect_true_2!(
            worklist_local1.pop(object.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local1.Pop(&object)",
            234
        );
    }
}

pub static WORK_LIST_TEST_FLUSH_TO_GLOBAL_POP_SEGMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_flush_to_global_pop_segment_test_test_info() {
    *WORK_LIST_TEST_FLUSH_TO_GLOBAL_POP_SEGMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0), c"FlushToGlobalPopSegment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 222)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), 222), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), 222), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWorkListTestFlushToGlobalPopSegmentTest>(TestFactoryImpl::<WorkListTestFlushToGlobalPopSegmentTest>::new_work_list_test_flush_to_global_pop_segment_test())).0).release().cast())
    };
}

impl WorkListTestFlushToGlobalPopSegmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_FLUSH_TO_GLOBAL_POP_SEGMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestFlushToGlobalPopSegmentTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestFlushToGlobalPopSegmentTest),
    pub delete: unsafe fn(*mut WorkListTestFlushToGlobalPopSegmentTest),
    pub set_up: unsafe fn(*mut WorkListTestFlushToGlobalPopSegmentTest),
    pub tear_down: unsafe fn(*mut WorkListTestFlushToGlobalPopSegmentTest),
    pub test_body: unsafe fn(*mut WorkListTestFlushToGlobalPopSegmentTest),
    pub setup: unsafe fn(*mut WorkListTestFlushToGlobalPopSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_FLUSH_TO_GLOBAL_POP_SEGMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestFlushToGlobalPopSegmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkListTestFlushToGlobalPopSegmentTestVtable {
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
pub struct WorkListTestClearTest {
    pub base: Test,
}

rt::derives!(WorkListTestClearTest, base: Test);

impl WorkListTestClearTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local = WorklistLocal::new(worklist));
        let mut object = Ptr::<SomeObject>::null();
        object = object.p().cast();
        worklist_local.push(object);
        worklist_local.publish();
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"1U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            244
        );
        worklist.clear();
        expect_true!(
            worklist.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist.IsEmpty()",
            246
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"0U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            247
        );
    }
}

pub static WORK_LIST_TEST_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_clear_test_test_info() {
    *WORK_LIST_TEST_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Clear".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    237,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                237,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                237,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestClearTest>(TestFactoryImpl::<
                    WorkListTestClearTest,
                >::new_work_list_test_clear_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestClearTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestClearTest),
    pub delete: unsafe fn(*mut WorkListTestClearTest),
    pub set_up: unsafe fn(*mut WorkListTestClearTest),
    pub tear_down: unsafe fn(*mut WorkListTestClearTest),
    pub test_body: unsafe fn(*mut WorkListTestClearTest),
    pub setup: unsafe fn(*mut WorkListTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestClearTestVtable {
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
pub struct WorkListTestSingleSegmentStealTest {
    pub base: Test,
}

rt::derives!(WorkListTestSingleSegmentStealTest, base: Test);

impl WorkListTestSingleSegmentStealTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local1 = WorklistLocal::new(worklist));
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local2 = WorklistLocal::new(worklist));
        let mut dummy = rt::room!(SomeObject);
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            worklist_local1.push(dummy.p());
        }
        worklist_local1.publish();
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"1U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            259
        );
        // Stealing.
        let mut retrieved: Ptr<SomeObject> = Ptr::null();
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            expect_true!(
                worklist_local2.pop(retrieved.p()),
                c"../../test/unittests/heap/base/worklist-unittest.cc",
                c"worklist_local2.Pop(&retrieved)",
                263
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"&dummy".p(), c"retrieved".p(), Ptr::to(&mut dummy.p()), retrieved.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            264,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_false_2!(
                worklist_local1.pop(retrieved.p()),
                c"../../test/unittests/heap/base/worklist-unittest.cc",
                c"worklist_local1.Pop(&retrieved)",
                265
            );
        }
        expect_true!(
            worklist.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist.IsEmpty()",
            267
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"0U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            268
        );
    }
}

pub static WORK_LIST_TEST_SINGLE_SEGMENT_STEAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_single_segment_steal_test_test_info() {
    *WORK_LIST_TEST_SINGLE_SEGMENT_STEAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SingleSegmentSteal".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    250,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                250,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                250,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestSingleSegmentStealTest>(
                    TestFactoryImpl::<WorkListTestSingleSegmentStealTest>::new_work_list_test_single_segment_steal_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestSingleSegmentStealTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_SINGLE_SEGMENT_STEAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSingleSegmentStealTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSingleSegmentStealTest),
    pub delete: unsafe fn(*mut WorkListTestSingleSegmentStealTest),
    pub set_up: unsafe fn(*mut WorkListTestSingleSegmentStealTest),
    pub tear_down: unsafe fn(*mut WorkListTestSingleSegmentStealTest),
    pub test_body: unsafe fn(*mut WorkListTestSingleSegmentStealTest),
    pub setup: unsafe fn(*mut WorkListTestSingleSegmentStealTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SINGLE_SEGMENT_STEAL_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestSingleSegmentStealTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkListTestSingleSegmentStealTestVtable {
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
pub struct WorkListTestMultipleSegmentsStolenTest {
    pub base: Test,
}

rt::derives!(WorkListTestMultipleSegmentsStolenTest, base: Test);

impl WorkListTestMultipleSegmentsStolenTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local1 = WorklistLocal::new(worklist));
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local2 = WorklistLocal::new(worklist));
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local3 = WorklistLocal::new(worklist));
        let mut dummy1 = rt::room!(SomeObject);
        let mut dummy2 = rt::room!(SomeObject);
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            worklist_local1.push(dummy1.p());
        }
        worklist_local1.publish();
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            worklist_local1.push(dummy2.p());
        }
        worklist_local1.publish();
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"2U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            286
        );
        // Stealing.
        let mut retrieved: Ptr<SomeObject> = Ptr::null();
        expect_true!(
            worklist_local2.pop(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local2.Pop(&retrieved)",
            289
        );
        let expect_bag2 = retrieved;
        expect_true!(
            worklist_local3.pop(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local3.Pop(&retrieved)",
            291
        );
        let expect_bag3 = retrieved;
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"0U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            293
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_some_object(c"expect_bag2".p(), c"expect_bag3".p(), expect_bag2.p(), expect_bag3.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                        294,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true!(
            expect_bag2 == dummy1.p() || expect_bag2 == dummy2.p(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"expect_bag2 == &dummy1 || expect_bag2 == &dummy2",
            295
        );
        expect_true!(
            expect_bag3 == dummy1.p() || expect_bag3 == dummy2.p(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"expect_bag3 == &dummy1 || expect_bag3 == &dummy2",
            296
        );
        for _ in 1..TestWorklist::MIN_SEGMENT_SIZE as usize {
            expect_true!(
                worklist_local2.pop(retrieved.p()),
                c"../../test/unittests/heap/base/worklist-unittest.cc",
                c"worklist_local2.Pop(&retrieved)",
                298
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"expect_bag2".p(), c"retrieved".p(), expect_bag2.p(), retrieved.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            299,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_false_2!(
                worklist_local1.pop(retrieved.p()),
                c"../../test/unittests/heap/base/worklist-unittest.cc",
                c"worklist_local1.Pop(&retrieved)",
                300
            );
        }
        for _ in 1..TestWorklist::MIN_SEGMENT_SIZE as usize {
            expect_true!(
                worklist_local3.pop(retrieved.p()),
                c"../../test/unittests/heap/base/worklist-unittest.cc",
                c"worklist_local3.Pop(&retrieved)",
                303
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"expect_bag3".p(), c"retrieved".p(), expect_bag3.p(), retrieved.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            304,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_false_2!(
                worklist_local1.pop(retrieved.p()),
                c"../../test/unittests/heap/base/worklist-unittest.cc",
                c"worklist_local1.Pop(&retrieved)",
                305
            );
        }
        expect_true_2!(
            worklist.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist.IsEmpty()",
            307
        );
    }
}

pub static WORK_LIST_TEST_MULTIPLE_SEGMENTS_STOLEN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_multiple_segments_stolen_test_test_info() {
    *WORK_LIST_TEST_MULTIPLE_SEGMENTS_STOLEN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0), c"MultipleSegmentsStolen".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 271)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), 271), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), 271), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWorkListTestMultipleSegmentsStolenTest>(TestFactoryImpl::<WorkListTestMultipleSegmentsStolenTest>::new_work_list_test_multiple_segments_stolen_test())).0).release().cast())
    };
}

impl WorkListTestMultipleSegmentsStolenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_MULTIPLE_SEGMENTS_STOLEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestMultipleSegmentsStolenTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestMultipleSegmentsStolenTest),
    pub delete: unsafe fn(*mut WorkListTestMultipleSegmentsStolenTest),
    pub set_up: unsafe fn(*mut WorkListTestMultipleSegmentsStolenTest),
    pub tear_down: unsafe fn(*mut WorkListTestMultipleSegmentsStolenTest),
    pub test_body: unsafe fn(*mut WorkListTestMultipleSegmentsStolenTest),
    pub setup: unsafe fn(*mut WorkListTestMultipleSegmentsStolenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_MULTIPLE_SEGMENTS_STOLEN_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestMultipleSegmentsStolenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkListTestMultipleSegmentsStolenTestVtable {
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
pub struct WorkListTestPushNewestPopNewestTest {
    pub base: Test,
}

rt::derives!(WorkListTestPushNewestPopNewestTest, base: Test);

impl WorkListTestPushNewestPopNewestTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local = WorklistLocal::new(worklist));
        let entries = (2 * TestWorklist::MIN_SEGMENT_SIZE) as usize;
        rt::local!(objects, [SomeObject; 128]);
        for object in rt::each_in(objects) {
            worklist_local.push_newest(object);
        }
        // Up to two segments stay local.
        expect_true!(
            worklist.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist.IsEmpty()",
            319
        );
        let mut retrieved: Ptr<SomeObject> = Ptr::null();
        let mut i = entries;
        while i > 0 {
            {
                expect_true!(
                    worklist_local.pop_newest(retrieved.p()),
                    c"../../test/unittests/heap/base/worklist-unittest.cc",
                    c"worklist_local.PopNewest(&retrieved)",
                    322
                );
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"&objects[i - 1]".p(), c"retrieved".p(), Ptr::to(&mut objects.cast::<SomeObject>().add(i - 1)), retrieved.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            323,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i -= 1;
        }
        expect_false_2!(
            worklist_local.pop_newest(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local.PopNewest(&retrieved)",
            325
        );
    }
}

pub static WORK_LIST_TEST_PUSH_NEWEST_POP_NEWEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_push_newest_pop_newest_test_test_info() {
    *WORK_LIST_TEST_PUSH_NEWEST_POP_NEWEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0), c"PushNewestPopNewest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 310)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), 310), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), 310), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWorkListTestPushNewestPopNewestTest>(TestFactoryImpl::<WorkListTestPushNewestPopNewestTest>::new_work_list_test_push_newest_pop_newest_test())).0).release().cast())
    };
}

impl WorkListTestPushNewestPopNewestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_PUSH_NEWEST_POP_NEWEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestPushNewestPopNewestTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestPushNewestPopNewestTest),
    pub delete: unsafe fn(*mut WorkListTestPushNewestPopNewestTest),
    pub set_up: unsafe fn(*mut WorkListTestPushNewestPopNewestTest),
    pub tear_down: unsafe fn(*mut WorkListTestPushNewestPopNewestTest),
    pub test_body: unsafe fn(*mut WorkListTestPushNewestPopNewestTest),
    pub setup: unsafe fn(*mut WorkListTestPushNewestPopNewestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_PUSH_NEWEST_POP_NEWEST_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestPushNewestPopNewestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkListTestPushNewestPopNewestTestVtable {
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
pub struct WorkListTestPushNewestPublishesOldestTest {
    pub base: Test,
}

rt::derives!(WorkListTestPushNewestPublishesOldestTest, base: Test);

impl WorkListTestPushNewestPublishesOldestTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local1 = WorklistLocal::new(worklist));
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local2 = WorklistLocal::new(worklist));
        let capacity = rt::scoped(create_temporary_segment(TestWorklist::MIN_SEGMENT_SIZE as usize))
            .0
            .arrow_worklist_segment()
            .base
            .capacity();
        rt::scoped!(vector<SomeObject, allocator<SomeObject>>, objects = vector::<SomeObject, allocator<SomeObject>>::with_n(2usize.wrapping_mul(capacity).wrapping_add(1)));
        for object in rt::each(objects.begin_mut().__i, objects.end_mut().__i) {
            worklist_local1.push_newest(object);
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"1U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            338
        );
        let mut retrieved: Ptr<SomeObject> = Ptr::null();
        // Entries have to be local before they can be popped.
        expect_false!(
            worklist_local2.pop_newest(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local2.PopNewest(&retrieved)",
            341
        );
        expect_true!(
            worklist_local2.steal_segment(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local2.StealSegment()",
            342
        );
        expect_true!(
            worklist.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist.IsEmpty()",
            343
        );
        let mut i = capacity;
        while i > 0 {
            {
                expect_true!(
                    worklist_local2.pop_newest(retrieved.p()),
                    c"../../test/unittests/heap/base/worklist-unittest.cc",
                    c"worklist_local2.PopNewest(&retrieved)",
                    345
                );
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"&objects[i - 1]".p(), c"retrieved".p(), Ptr::to(&mut objects.index_mut(i - 1)), retrieved.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            346,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i -= 1;
        }
        expect_false!(
            worklist_local2.pop_newest(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local2.PopNewest(&retrieved)",
            348
        );
        expect_false!(
            worklist_local2.steal_segment(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local2.StealSegment()",
            349
        );
        let mut i = objects.size();
        while i > capacity {
            {
                expect_true!(
                    worklist_local1.pop_newest(retrieved.p()),
                    c"../../test/unittests/heap/base/worklist-unittest.cc",
                    c"worklist_local1.PopNewest(&retrieved)",
                    351
                );
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"&objects[i - 1]".p(), c"retrieved".p(), Ptr::to(&mut objects.index_mut(i - 1)), retrieved.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            352,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i -= 1;
        }
        expect_false_2!(
            worklist_local1.pop_newest(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local1.PopNewest(&retrieved)",
            354
        );
    }
}

pub static WORK_LIST_TEST_PUSH_NEWEST_PUBLISHES_OLDEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_push_newest_publishes_oldest_test_test_info() {
    *WORK_LIST_TEST_PUSH_NEWEST_PUBLISHES_OLDEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0), c"PushNewestPublishesOldest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 328)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), 328), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".p(), 328), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWorkListTestPushNewestPublishesOldestTest>(TestFactoryImpl::<WorkListTestPushNewestPublishesOldestTest>::new_work_list_test_push_newest_publishes_oldest_test())).0).release().cast())
    };
}

impl WorkListTestPushNewestPublishesOldestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_PUSH_NEWEST_PUBLISHES_OLDEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestPushNewestPublishesOldestTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestPushNewestPublishesOldestTest),
    pub delete: unsafe fn(*mut WorkListTestPushNewestPublishesOldestTest),
    pub set_up: unsafe fn(*mut WorkListTestPushNewestPublishesOldestTest),
    pub tear_down: unsafe fn(*mut WorkListTestPushNewestPublishesOldestTest),
    pub test_body: unsafe fn(*mut WorkListTestPushNewestPublishesOldestTest),
    pub setup: unsafe fn(*mut WorkListTestPushNewestPublishesOldestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_PUSH_NEWEST_PUBLISHES_OLDEST_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestPushNewestPublishesOldestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkListTestPushNewestPublishesOldestTestVtable {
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
pub struct WorkListTestShareOldestTest {
    pub base: Test,
}

rt::derives!(WorkListTestShareOldestTest, base: Test);

impl WorkListTestShareOldestTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local1 = WorklistLocal::new(worklist));
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local2 = WorklistLocal::new(worklist));
        expect_false!(
            worklist_local1.share_oldest(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local1.ShareOldest()",
            361
        );
        rt::local!(objects, [SomeObject; 5]);
        worklist_local1.push_newest(objects[0].p());
        // The last entry is kept.
        expect_false!(
            worklist_local1.share_oldest(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local1.ShareOldest()",
            365
        );
        for i in 1..5usize {
            worklist_local1.push_newest(objects.cast::<SomeObject>().add(i));
        }
        expect_true!(
            worklist_local1.share_oldest(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local1.ShareOldest()",
            369
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"1U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            370
        );
        let mut retrieved: Ptr<SomeObject> = Ptr::null();
        expect_true!(
            worklist_local2.steal_segment(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local2.StealSegment()",
            372
        );
        let mut i: usize = 2;
        while i > 0 {
            {
                expect_true!(
                    worklist_local2.pop_newest(retrieved.p()),
                    c"../../test/unittests/heap/base/worklist-unittest.cc",
                    c"worklist_local2.PopNewest(&retrieved)",
                    374
                );
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"&objects[i - 1]".p(), c"retrieved".p(), Ptr::to(&mut objects.cast::<SomeObject>().add(i - 1)), retrieved.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            375,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i -= 1;
        }
        expect_false!(
            worklist_local2.pop_newest(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local2.PopNewest(&retrieved)",
            377
        );
        let mut i: usize = 5;
        while i > 2 {
            {
                expect_true!(
                    worklist_local1.pop_newest(retrieved.p()),
                    c"../../test/unittests/heap/base/worklist-unittest.cc",
                    c"worklist_local1.PopNewest(&retrieved)",
                    379
                );
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"&objects[i - 1]".p(), c"retrieved".p(), Ptr::to(&mut objects.cast::<SomeObject>().add(i - 1)), retrieved.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            380,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i -= 1;
        }
        expect_false_2!(
            worklist_local1.pop_newest(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local1.PopNewest(&retrieved)",
            382
        );
    }
}

pub static WORK_LIST_TEST_SHARE_OLDEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_share_oldest_test_test_info() {
    *WORK_LIST_TEST_SHARE_OLDEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ShareOldest".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    357,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                357,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                357,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestShareOldestTest>(
                    TestFactoryImpl::<WorkListTestShareOldestTest>::new_work_list_test_share_oldest_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestShareOldestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_SHARE_OLDEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestShareOldestTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestShareOldestTest),
    pub delete: unsafe fn(*mut WorkListTestShareOldestTest),
    pub set_up: unsafe fn(*mut WorkListTestShareOldestTest),
    pub tear_down: unsafe fn(*mut WorkListTestShareOldestTest),
    pub test_body: unsafe fn(*mut WorkListTestShareOldestTest),
    pub setup: unsafe fn(*mut WorkListTestShareOldestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SHARE_OLDEST_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestShareOldestTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkListTestShareOldestTestVtable {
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
pub struct WorkListTestShareOldestSegmentTest {
    pub base: Test,
}

rt::derives!(WorkListTestShareOldestSegmentTest, base: Test);

impl WorkListTestShareOldestSegmentTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local1 = WorklistLocal::new(worklist));
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local2 = WorklistLocal::new(worklist));
        let capacity = rt::scoped(create_temporary_segment(TestWorklist::MIN_SEGMENT_SIZE as usize))
            .0
            .arrow_worklist_segment()
            .base
            .capacity();
        rt::scoped!(vector<SomeObject, allocator<SomeObject>>, objects = vector::<SomeObject, allocator<SomeObject>>::with_n(capacity.wrapping_add(1)));
        for object in rt::each(objects.begin_mut().__i, objects.end_mut().__i) {
            worklist_local1.push_newest(object);
        }
        expect_true!(
            worklist.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist.IsEmpty()",
            395
        );
        expect_true!(
            worklist_local1.share_oldest(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local1.ShareOldest()",
            396
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut worklist.size()),
            u32,
            usize,
            c"1U",
            c"worklist.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            397
        );
        let mut retrieved: Ptr<SomeObject> = Ptr::null();
        expect_true!(
            worklist_local1.pop_newest(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local1.PopNewest(&retrieved)",
            399
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"&objects[capacity]".p(), c"retrieved".p(), Ptr::to(&mut objects.index_mut(capacity)), retrieved.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                        400,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false!(
            worklist_local1.pop_newest(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local1.PopNewest(&retrieved)",
            401
        );
        // Entries can also be popped in the usual way.
        let mut i = capacity;
        while i > 0 {
            {
                expect_true!(
                    worklist_local2.pop(retrieved.p()),
                    c"../../test/unittests/heap/base/worklist-unittest.cc",
                    c"worklist_local2.Pop(&retrieved)",
                    404
                );
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"&objects[i - 1]".p(), c"retrieved".p(), Ptr::to(&mut objects.index_mut(i - 1)), retrieved.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            405,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i -= 1;
        }
        expect_false_2!(
            worklist_local2.pop(retrieved.p()),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local2.Pop(&retrieved)",
            407
        );
    }
}

pub static WORK_LIST_TEST_SHARE_OLDEST_SEGMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_share_oldest_segment_test_test_info() {
    *WORK_LIST_TEST_SHARE_OLDEST_SEGMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ShareOldestSegment".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    385,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                385,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                385,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestShareOldestSegmentTest>(
                    TestFactoryImpl::<WorkListTestShareOldestSegmentTest>::new_work_list_test_share_oldest_segment_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestShareOldestSegmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_SHARE_OLDEST_SEGMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestShareOldestSegmentTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestShareOldestSegmentTest),
    pub delete: unsafe fn(*mut WorkListTestShareOldestSegmentTest),
    pub set_up: unsafe fn(*mut WorkListTestShareOldestSegmentTest),
    pub tear_down: unsafe fn(*mut WorkListTestShareOldestSegmentTest),
    pub test_body: unsafe fn(*mut WorkListTestShareOldestSegmentTest),
    pub setup: unsafe fn(*mut WorkListTestShareOldestSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SHARE_OLDEST_SEGMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestShareOldestSegmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkListTestShareOldestSegmentTestVtable {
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
pub struct WorkListTestMergeGlobalPoolTest {
    pub base: Test,
}

rt::derives!(WorkListTestMergeGlobalPoolTest, base: Test);

impl WorkListTestMergeGlobalPoolTest {
    pub unsafe fn test_body(&self) {
        rt::object!(worklist1 = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local1 = WorklistLocal::new(worklist1));
        let mut dummy = rt::room!(SomeObject);
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            worklist_local1.push(dummy.p());
        }
        // One more push/pop to publish the full segment.
        worklist_local1.publish();
        // Merging global pool into a new Worklist.
        rt::object!(worklist2 = TestWorklist::construct());
        rt::scoped!(WorklistLocal<Ptr<SomeObject>, 64>, worklist_local2 = WorklistLocal::new(worklist2));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut worklist2.size()),
            u32,
            usize,
            c"0U",
            c"worklist2.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            422
        );
        worklist2.merge(worklist1);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut worklist2.size()),
            u32,
            usize,
            c"1U",
            c"worklist2.Size()",
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            424
        );
        expect_false!(
            worklist2.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist2.IsEmpty()",
            425
        );
        let mut retrieved: Ptr<SomeObject> = Ptr::null();
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            expect_true!(
                worklist_local2.pop(retrieved.p()),
                c"../../test/unittests/heap/base/worklist-unittest.cc",
                c"worklist_local2.Pop(&retrieved)",
                428
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<SomeObject>, Ptr<SomeObject>, ()>(c"&dummy".p(), c"retrieved".p(), Ptr::to(&mut dummy.p()), retrieved.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            429,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_false_2!(
                worklist_local1.pop(retrieved.p()),
                c"../../test/unittests/heap/base/worklist-unittest.cc",
                c"worklist_local1.Pop(&retrieved)",
                430
            );
        }
        expect_true!(
            worklist1.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist1.IsEmpty()",
            432
        );
        expect_true_2!(
            worklist2.is_empty(),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist2.IsEmpty()",
            433
        );
    }
}

pub static WORK_LIST_TEST_MERGE_GLOBAL_POOL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_merge_global_pool_test_test_info() {
    *WORK_LIST_TEST_MERGE_GLOBAL_POOL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WorkListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MergeGlobalPool".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    410,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                410,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".p(),
                410,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWorkListTestMergeGlobalPoolTest>(
                    TestFactoryImpl::<WorkListTestMergeGlobalPoolTest>::new_work_list_test_merge_global_pool_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WorkListTestMergeGlobalPoolTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WORK_LIST_TEST_MERGE_GLOBAL_POOL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestMergeGlobalPoolTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestMergeGlobalPoolTest),
    pub delete: unsafe fn(*mut WorkListTestMergeGlobalPoolTest),
    pub set_up: unsafe fn(*mut WorkListTestMergeGlobalPoolTest),
    pub tear_down: unsafe fn(*mut WorkListTestMergeGlobalPoolTest),
    pub test_body: unsafe fn(*mut WorkListTestMergeGlobalPoolTest),
    pub setup: unsafe fn(*mut WorkListTestMergeGlobalPoolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_MERGE_GLOBAL_POOL_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestMergeGlobalPoolTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkListTestMergeGlobalPoolTestVtable {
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
