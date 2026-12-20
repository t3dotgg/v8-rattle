// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/caged-heap-unittest.cc

use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, AgeTableAge, CagedHeapLocalData};
use crate::lib::memory::{
    UniquePtrCagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest,
    UniquePtrCagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest, UniquePtrDeathTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_caged_heap_death_test, get_type_id_caged_heap_test,
};
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapDeathTest {
    pub base: TestWithHeap,
}

impl CagedHeapDeathTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const CAGED_HEAP_DEATH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapDeathTestVtable {
    pub destroy: unsafe fn(*mut CagedHeapDeathTest),
    pub delete: unsafe fn(*mut CagedHeapDeathTest),
    pub set_up: unsafe fn(*mut CagedHeapDeathTest),
    pub tear_down: unsafe fn(*mut CagedHeapDeathTest),
    pub test_body: unsafe fn(*mut CagedHeapDeathTest),
    pub setup: unsafe fn(*mut CagedHeapDeathTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CAGED_HEAP_DEATH_TEST_VTABLE: rt::Const<(rt::VTable<CagedHeapDeathTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CagedHeapDeathTestVtable {
            destroy: CagedHeapDeathTest::destroy,
            delete: |p0| unsafe {
                CagedHeapDeathTest::destroy(p0);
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
pub struct CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest {
    pub base: CagedHeapDeathTest,
}

impl CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        // Test cannot run if Generational GC was already enabled.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapBase::generational_gc_supported(Heap::from(
                        TestWithHeap::get_heap(&raw const (*this).base.base)
                    )
                        as *const HeapBase)),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        20,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Heap::From(GetHeap())->generational_gc_supported()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"CagedHeapLocalData::Get().age_table.SetAge(0, AgeTable::Age::kOld)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                        23,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                AgeTable::set_age(&raw mut (*CagedHeapLocalData::get()).age_table, 0, AgeTableAge::Old);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                        23,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CagedHeapDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AgeTableUncommittedBeforeGenerationalGCEnabled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            get_type_id_caged_heap_death_test(),
            SuiteApiResolver::<CagedHeapDeathTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<CagedHeapDeathTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                18,
            ),
            UniquePtrCagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest>>(TestFactoryImplVtable::<CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest>::new_caged_heap_death_test_age_table_uncommitted_before_generational_gc_enabled_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CagedHeapDeathTest::construct(this as *mut CagedHeapDeathTest);
        *(this as *mut *const rt::Table) =
            &raw const CAGED_HEAP_DEATH_TEST_AGE_TABLE_UNCOMMITTED_BEFORE_GENERATIONAL_GC_ENABLED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CagedHeapDeathTest::destroy(this as *mut CagedHeapDeathTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTestVtable {
    pub destroy: unsafe fn(*mut CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest),
    pub delete: unsafe fn(*mut CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest),
    pub set_up: unsafe fn(*mut CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest),
    pub tear_down: unsafe fn(*mut CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest),
    pub test_body: unsafe fn(*mut CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest),
    pub setup: unsafe fn(
        *mut CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CAGED_HEAP_DEATH_TEST_AGE_TABLE_UNCOMMITTED_BEFORE_GENERATIONAL_GC_ENABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTestVtable {
        destroy: CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest::destroy,
        delete: |p0| unsafe {
            CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapTest {
    pub base: TestWithHeap,
}

impl CagedHeapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const CAGED_HEAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapTestVtable {
    pub destroy: unsafe fn(*mut CagedHeapTest),
    pub delete: unsafe fn(*mut CagedHeapTest),
    pub set_up: unsafe fn(*mut CagedHeapTest),
    pub tear_down: unsafe fn(*mut CagedHeapTest),
    pub test_body: unsafe fn(*mut CagedHeapTest),
    pub setup: unsafe fn(*mut CagedHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CAGED_HEAP_TEST_VTABLE: rt::Const<(rt::VTable<CagedHeapTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CagedHeapTestVtable {
        destroy: CagedHeapTest::destroy,
        delete: |p0| unsafe {
            CagedHeapTest::destroy(p0);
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
pub struct CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest {
    pub base: CagedHeapTest,
}

impl CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test cannot run if Generational GC was already enabled.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapBase::generational_gc_supported(Heap::from(
                        TestWithHeap::get_heap(&raw const (*this).base.base)
                    )
                        as *const HeapBase)),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        30,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Heap::From(GetHeap())->generational_gc_supported()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let object = TestWithPlatform::get_platform(&raw const (*this).base.base.base) as *mut DefaultPlatform;
        CagedHeap::commit_age_table(DefaultPlatform::get_page_allocator(object));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<AgeTableAge, AgeTableAge>(
                &raw mut gtest_ar,
                c"CagedHeapLocalData::Get().age_table.GetAge(0)".as_ptr(),
                c"AgeTable::Age::kOld".as_ptr(),
                &AgeTable::get_age(&raw const (*CagedHeapLocalData::get()).age_table, 0),
                &AgeTableAge::Old,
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
                        c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CAGED_HEAP_TEST_AGE_TABLE_COMMITTED_AFTER_GENERATIONAL_GC_ENABLED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_caged_heap_test_age_table_committed_after_generational_gc_enabled_test_test_info() {
    *CAGED_HEAP_TEST_AGE_TABLE_COMMITTED_AFTER_GENERATIONAL_GC_ENABLED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CagedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AgeTableCommittedAfterGenerationalGCEnabled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    28,
                );
                t_2.live()
            },
            get_type_id_caged_heap_test(),
            SuiteApiResolver::<CagedHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                28,
            ),
            SuiteApiResolver::<CagedHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                28,
            ),
            UniquePtrCagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest>>(TestFactoryImplVtable::<CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest>::new_caged_heap_test_age_table_committed_after_generational_gc_enabled_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CagedHeapTest::construct(this as *mut CagedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const CAGED_HEAP_TEST_AGE_TABLE_COMMITTED_AFTER_GENERATIONAL_GC_ENABLED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CagedHeapTest::destroy(this as *mut CagedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTestVtable {
    pub destroy: unsafe fn(*mut CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest),
    pub delete: unsafe fn(*mut CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest),
    pub set_up: unsafe fn(*mut CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest),
    pub tear_down: unsafe fn(*mut CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest),
    pub test_body: unsafe fn(*mut CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest),
    pub setup: unsafe fn(
        *mut CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CAGED_HEAP_TEST_AGE_TABLE_COMMITTED_AFTER_GENERATIONAL_GC_ENABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTestVtable {
        destroy: CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest::destroy,
        delete: |p0| unsafe {
            CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
