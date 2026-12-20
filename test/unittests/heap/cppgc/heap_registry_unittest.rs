// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-registry-unittest.cc

use crate::include::cppgc::allocation::{AllocationDispatcher, CanContainMixins, make_garbage_collected_allocation_handle};
use crate::include::cppgc::heap::{Heap, HeapOptions};
use crate::include::cppgc::platform::Platform;
use crate::lib::algorithm::find_wrap_iter;
use crate::lib::iterator::eq_wrap_iter_wrap_iter;
use crate::lib::memory::{
    UniquePtrHeapRegistryTestDoesNotFindNullptrTest, UniquePtrHeapRegistryTestDoesNotFindOffHeapTest,
    UniquePtrHeapRegistryTestDoesNotFindStackAddressTest, UniquePtrHeapRegistryTestEmptyTest,
    UniquePtrHeapRegistryTestFindsRightHeapForOnHeapAddressTest, UniquePtrHeapRegistryTestRegisterUnregisterHeapsTest,
    allocator, default_delete, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::heap::cppgc_internal::heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::process_heap::HeapRegistry;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_heap_registry_test;
use crate::test_::unittests::heap::cppgc::tests::{TEST_WITH_PLATFORM_PLATFORM, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest {
    pub base: TestWithPlatform,
}

impl HeapRegistryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(HEAP_REGISTRY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithPlatform::destroy(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTest),
    pub delete: unsafe fn(*mut HeapRegistryTest),
    pub set_up: unsafe fn(*mut HeapRegistryTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTest),
    pub test_body: unsafe fn(*mut HeapRegistryTest),
    pub setup: unsafe fn(*mut HeapRegistryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_VTABLE: rt::Const<(rt::VTable<HeapRegistryTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapRegistryTestVtable {
        destroy: HeapRegistryTest::destroy,
        delete: |p0| unsafe {
            HeapRegistryTest::destroy(p0);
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
pub struct HeapRegistryTestEmptyTest {
    pub base: HeapRegistryTest,
}

impl HeapRegistryTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HeapRegistry::GetRegisteredHeapsForTesting().size()".as_ptr(),
                &0,
                &vector::<*mut HeapBase, allocator<*mut HeapBase>>::size(
                    HeapRegistry::get_registered_heaps_for_testing(),
                ),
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
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        20,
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"HeapRegistryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                19,
            ))
            .0,
            get_type_id_heap_registry_test(),
            SuiteApiResolver::<HeapRegistryTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<HeapRegistryTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                19,
            ),
            UniquePtrHeapRegistryTestEmptyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<HeapRegistryTestEmptyTest>,
                    UniquePtrHeapRegistryTestEmptyTest,
                >(
                    TestFactoryImpl::<HeapRegistryTestEmptyTest>::new_heap_registry_test_empty_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl HeapRegistryTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapRegistryTest::construct(this as *mut HeapRegistryTest);
        *(this as *mut *const rt::Table) = rt::table!(HEAP_REGISTRY_TEST_EMPTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapRegistryTest::destroy(this as *mut HeapRegistryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTestEmptyTest),
    pub delete: unsafe fn(*mut HeapRegistryTestEmptyTest),
    pub set_up: unsafe fn(*mut HeapRegistryTestEmptyTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTestEmptyTest),
    pub test_body: unsafe fn(*mut HeapRegistryTestEmptyTest),
    pub setup: unsafe fn(*mut HeapRegistryTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<HeapRegistryTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapRegistryTestEmptyTestVtable {
            destroy: HeapRegistryTestEmptyTest::destroy,
            delete: |p0| unsafe {
                HeapRegistryTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HeapRegistryTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn contains(storage: *const vector<*mut HeapBase, allocator<*mut HeapBase>>, needle: *const Heap) -> bool {
    !eq_wrap_iter_wrap_iter::<*mut HeapBase>(
        vector::<*mut HeapBase, allocator<*mut HeapBase>>::end(storage),
        find_wrap_iter::<*const *mut HeapBase, *const HeapBase>(
            vector::<*mut HeapBase, allocator<*mut HeapBase>>::begin(storage),
            vector::<*mut HeapBase, allocator<*mut HeapBase>>::end(storage),
            &heap::Heap::as_base(heap::Heap::from(needle)),
        ),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestRegisterUnregisterHeapsTest {
    pub base: HeapRegistryTest,
}

impl HeapRegistryTestRegisterUnregisterHeapsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let storage = HeapRegistry::get_registered_heaps_for_testing();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"storage.size()".as_ptr(),
                &0,
                &vector::<*mut HeapBase, allocator<*mut HeapBase>>::size(storage),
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
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap1 = {
                rt::temp!(t, HeapOptions);
                Heap::create(<shared_ptr<Platform>>::from_shared_ptr_copy_test_platform(*TEST_WITH_PLATFORM_PLATFORM.p()), {
                    HeapOptions::default(t.p());
                    t.live()
                })
            });
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains(storage, heap1.get())),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc"),
                            38,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Contains(storage, heap1.get())".as_ptr(),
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
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"storage.size()".as_ptr(),
                    &1,
                    &vector::<*mut HeapBase, allocator<*mut HeapBase>>::size(storage),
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
                            c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                            39,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap2 = {
                    rt::temp!(t, HeapOptions);
                    Heap::create(<shared_ptr<Platform>>::from_shared_ptr_copy_test_platform(*TEST_WITH_PLATFORM_PLATFORM.p()), {
                        HeapOptions::default(t.p());
                        t.live()
                    })
                });
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(contains(storage, heap1.get())),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc"),
                                42,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Contains(storage, heap1.get())".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(contains(storage, heap2.get())),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc"),
                                43,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Contains(storage, heap2.get())".as_ptr(),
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
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"2u".as_ptr(),
                        c"storage.size()".as_ptr(),
                        &2,
                        &vector::<*mut HeapBase, allocator<*mut HeapBase>>::size(storage),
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
                                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                                44,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(contains(storage, heap1.get())),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc"),
                            46,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Contains(storage, heap1.get())".as_ptr(),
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
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"storage.size()".as_ptr(),
                    &1,
                    &vector::<*mut HeapBase, allocator<*mut HeapBase>>::size(storage),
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
                            c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"storage.size()".as_ptr(),
                &0,
                &vector::<*mut HeapBase, allocator<*mut HeapBase>>::size(storage),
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
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_REGISTRY_TEST_REGISTER_UNREGISTER_HEAPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_registry_test_register_unregister_heaps_test_test_info() {
    *HEAP_REGISTRY_TEST_REGISTER_UNREGISTER_HEAPS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"HeapRegistryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RegisterUnregisterHeaps".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 33)).0, get_type_id_heap_registry_test(), SuiteApiResolver::<HeapRegistryTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), 33), SuiteApiResolver::<HeapRegistryTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), 33), UniquePtrHeapRegistryTestRegisterUnregisterHeapsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<HeapRegistryTestRegisterUnregisterHeapsTest>, UniquePtrHeapRegistryTestRegisterUnregisterHeapsTest>(TestFactoryImpl::<HeapRegistryTestRegisterUnregisterHeapsTest>::new_heap_registry_test_register_unregister_heaps_test())).0) as *mut TestFactoryBase)
    };
}

impl HeapRegistryTestRegisterUnregisterHeapsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapRegistryTest::construct(this as *mut HeapRegistryTest);
        *(this as *mut *const rt::Table) = rt::table!(HEAP_REGISTRY_TEST_REGISTER_UNREGISTER_HEAPS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapRegistryTest::destroy(this as *mut HeapRegistryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestRegisterUnregisterHeapsTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTestRegisterUnregisterHeapsTest),
    pub delete: unsafe fn(*mut HeapRegistryTestRegisterUnregisterHeapsTest),
    pub set_up: unsafe fn(*mut HeapRegistryTestRegisterUnregisterHeapsTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTestRegisterUnregisterHeapsTest),
    pub test_body: unsafe fn(*mut HeapRegistryTestRegisterUnregisterHeapsTest),
    pub setup: unsafe fn(*mut HeapRegistryTestRegisterUnregisterHeapsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_REGISTER_UNREGISTER_HEAPS_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTestRegisterUnregisterHeapsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapRegistryTestRegisterUnregisterHeapsTestVtable {
        destroy: HeapRegistryTestRegisterUnregisterHeapsTest::destroy,
        delete: |p0| unsafe {
            HeapRegistryTestRegisterUnregisterHeapsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapRegistryTestRegisterUnregisterHeapsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestDoesNotFindNullptrTest {
    pub base: HeapRegistryTest,
}

impl HeapRegistryTestDoesNotFindNullptrTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _heap = rt::scoped({
            rt::temp!(t, HeapOptions);
            Heap::create(
                <shared_ptr<Platform>>::from_shared_ptr_copy_test_platform(*TEST_WITH_PLATFORM_PLATFORM.p()),
                {
                    HeapOptions::default(t.p());
                    t.live()
                },
            )
        });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<HeapBase>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"HeapRegistry::TryFromManagedPointer(nullptr)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                HeapRegistry::try_from_managed_pointer(std::ptr::null::<rt::c_void>()),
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
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_REGISTRY_TEST_DOES_NOT_FIND_NULLPTR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_registry_test_does_not_find_nullptr_test_test_info() {
    *HEAP_REGISTRY_TEST_DOES_NOT_FIND_NULLPTR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"HeapRegistryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DoesNotFindNullptr".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 52)).0, get_type_id_heap_registry_test(), SuiteApiResolver::<HeapRegistryTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), 52), SuiteApiResolver::<HeapRegistryTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), 52), UniquePtrHeapRegistryTestDoesNotFindNullptrTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<HeapRegistryTestDoesNotFindNullptrTest>, UniquePtrHeapRegistryTestDoesNotFindNullptrTest>(TestFactoryImpl::<HeapRegistryTestDoesNotFindNullptrTest>::new_heap_registry_test_does_not_find_nullptr_test())).0) as *mut TestFactoryBase)
    };
}

impl HeapRegistryTestDoesNotFindNullptrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapRegistryTest::construct(this as *mut HeapRegistryTest);
        *(this as *mut *const rt::Table) = rt::table!(HEAP_REGISTRY_TEST_DOES_NOT_FIND_NULLPTR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapRegistryTest::destroy(this as *mut HeapRegistryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestDoesNotFindNullptrTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTestDoesNotFindNullptrTest),
    pub delete: unsafe fn(*mut HeapRegistryTestDoesNotFindNullptrTest),
    pub set_up: unsafe fn(*mut HeapRegistryTestDoesNotFindNullptrTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTestDoesNotFindNullptrTest),
    pub test_body: unsafe fn(*mut HeapRegistryTestDoesNotFindNullptrTest),
    pub setup: unsafe fn(*mut HeapRegistryTestDoesNotFindNullptrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_DOES_NOT_FIND_NULLPTR_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTestDoesNotFindNullptrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapRegistryTestDoesNotFindNullptrTestVtable {
        destroy: HeapRegistryTestDoesNotFindNullptrTest::destroy,
        delete: |p0| unsafe {
            HeapRegistryTestDoesNotFindNullptrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapRegistryTestDoesNotFindNullptrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestDoesNotFindStackAddressTest {
    pub base: HeapRegistryTest,
}

impl HeapRegistryTestDoesNotFindStackAddressTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap = {
            rt::temp!(t, HeapOptions);
            Heap::create(<shared_ptr<Platform>>::from_shared_ptr_copy_test_platform(*TEST_WITH_PLATFORM_PLATFORM.p()), {
                HeapOptions::default(t.p());
                t.live()
            })
        });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<HeapBase>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"HeapRegistry::TryFromManagedPointer(&heap)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                HeapRegistry::try_from_managed_pointer(&raw const heap as *const rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_REGISTRY_TEST_DOES_NOT_FIND_STACK_ADDRESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_registry_test_does_not_find_stack_address_test_test_info() {
    *HEAP_REGISTRY_TEST_DOES_NOT_FIND_STACK_ADDRESS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"HeapRegistryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DoesNotFindStackAddress".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 57)).0, get_type_id_heap_registry_test(), SuiteApiResolver::<HeapRegistryTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), 57), SuiteApiResolver::<HeapRegistryTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), 57), UniquePtrHeapRegistryTestDoesNotFindStackAddressTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<HeapRegistryTestDoesNotFindStackAddressTest>, UniquePtrHeapRegistryTestDoesNotFindStackAddressTest>(TestFactoryImpl::<HeapRegistryTestDoesNotFindStackAddressTest>::new_heap_registry_test_does_not_find_stack_address_test())).0) as *mut TestFactoryBase)
    };
}

impl HeapRegistryTestDoesNotFindStackAddressTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapRegistryTest::construct(this as *mut HeapRegistryTest);
        *(this as *mut *const rt::Table) = rt::table!(HEAP_REGISTRY_TEST_DOES_NOT_FIND_STACK_ADDRESS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapRegistryTest::destroy(this as *mut HeapRegistryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestDoesNotFindStackAddressTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTestDoesNotFindStackAddressTest),
    pub delete: unsafe fn(*mut HeapRegistryTestDoesNotFindStackAddressTest),
    pub set_up: unsafe fn(*mut HeapRegistryTestDoesNotFindStackAddressTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTestDoesNotFindStackAddressTest),
    pub test_body: unsafe fn(*mut HeapRegistryTestDoesNotFindStackAddressTest),
    pub setup: unsafe fn(*mut HeapRegistryTestDoesNotFindStackAddressTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_DOES_NOT_FIND_STACK_ADDRESS_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTestDoesNotFindStackAddressTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapRegistryTestDoesNotFindStackAddressTestVtable {
        destroy: HeapRegistryTestDoesNotFindStackAddressTest::destroy,
        delete: |p0| unsafe {
            HeapRegistryTestDoesNotFindStackAddressTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapRegistryTestDoesNotFindStackAddressTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestDoesNotFindOffHeapTest {
    pub base: HeapRegistryTest,
}

impl HeapRegistryTestDoesNotFindOffHeapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _heap = rt::scoped({
            rt::temp!(t, HeapOptions);
            Heap::create(
                <shared_ptr<Platform>>::from_shared_ptr_copy_test_platform(*TEST_WITH_PLATFORM_PLATFORM.p()),
                {
                    HeapOptions::default(t.p());
                    t.live()
                },
            )
        });
        rt::scoped!(unique_ptr<i8, default_delete<i8>>, dummy = make_unique::<i8, unique_ptr<i8, default_delete<i8>>>(0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<HeapBase>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"HeapRegistry::TryFromManagedPointer(dummy.get())".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                HeapRegistry::try_from_managed_pointer(dummy.get() as *const rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_REGISTRY_TEST_DOES_NOT_FIND_OFF_HEAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_registry_test_does_not_find_off_heap_test_test_info() {
    *HEAP_REGISTRY_TEST_DOES_NOT_FIND_OFF_HEAP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"HeapRegistryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DoesNotFindOffHeap".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 62)).0, get_type_id_heap_registry_test(), SuiteApiResolver::<HeapRegistryTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), 62), SuiteApiResolver::<HeapRegistryTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), 62), UniquePtrHeapRegistryTestDoesNotFindOffHeapTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<HeapRegistryTestDoesNotFindOffHeapTest>, UniquePtrHeapRegistryTestDoesNotFindOffHeapTest>(TestFactoryImpl::<HeapRegistryTestDoesNotFindOffHeapTest>::new_heap_registry_test_does_not_find_off_heap_test())).0) as *mut TestFactoryBase)
    };
}

impl HeapRegistryTestDoesNotFindOffHeapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapRegistryTest::construct(this as *mut HeapRegistryTest);
        *(this as *mut *const rt::Table) = rt::table!(HEAP_REGISTRY_TEST_DOES_NOT_FIND_OFF_HEAP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapRegistryTest::destroy(this as *mut HeapRegistryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestDoesNotFindOffHeapTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTestDoesNotFindOffHeapTest),
    pub delete: unsafe fn(*mut HeapRegistryTestDoesNotFindOffHeapTest),
    pub set_up: unsafe fn(*mut HeapRegistryTestDoesNotFindOffHeapTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTestDoesNotFindOffHeapTest),
    pub test_body: unsafe fn(*mut HeapRegistryTestDoesNotFindOffHeapTest),
    pub setup: unsafe fn(*mut HeapRegistryTestDoesNotFindOffHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_DOES_NOT_FIND_OFF_HEAP_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTestDoesNotFindOffHeapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapRegistryTestDoesNotFindOffHeapTestVtable {
        destroy: HeapRegistryTestDoesNotFindOffHeapTest::destroy,
        delete: |p0| unsafe {
            HeapRegistryTestDoesNotFindOffHeapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapRegistryTestDoesNotFindOffHeapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestFindsRightHeapForOnHeapAddressTest {
    pub base: HeapRegistryTest,
}

impl HeapRegistryTestFindsRightHeapForOnHeapAddressTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap1 = {
            rt::temp!(t, HeapOptions);
            Heap::create(<shared_ptr<Platform>>::from_shared_ptr_copy_test_platform(*TEST_WITH_PLATFORM_PLATFORM.p()), {
                HeapOptions::default(t.p());
                t.live()
            })
        });
        rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap2 = {
            rt::temp!(t, HeapOptions);
            Heap::create(<shared_ptr<Platform>>::from_shared_ptr_copy_test_platform(*TEST_WITH_PLATFORM_PLATFORM.p()), {
                HeapOptions::default(t.p());
                t.live()
            })
        });
        let o = make_garbage_collected_allocation_handle::<
            GCed,
            AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(Heap::get_allocation_handle(heap1.arrow()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut HeapBase, *mut HeapBase>(
                &raw mut gtest_ar,
                c"&cppgc::internal::Heap::From(heap1.get())->AsBase()".as_ptr(),
                c"HeapRegistry::TryFromManagedPointer(o)".as_ptr(),
                &heap::Heap::as_base_mut(heap::Heap::from_mut(heap1.get())),
                &HeapRegistry::try_from_managed_pointer(o as *const rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<HeapBase>(
                &raw mut gtest_ar,
                c"&cppgc::internal::Heap::From(heap2.get())->AsBase()".as_ptr(),
                c"HeapRegistry::TryFromManagedPointer(o)".as_ptr(),
                &heap::Heap::as_base_mut(heap::Heap::from_mut(heap2.get())),
                &HeapRegistry::try_from_managed_pointer(o as *const rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_REGISTRY_TEST_FINDS_RIGHT_HEAP_FOR_ON_HEAP_ADDRESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_registry_test_finds_right_heap_for_on_heap_address_test_test_info() {
    *HEAP_REGISTRY_TEST_FINDS_RIGHT_HEAP_FOR_ON_HEAP_ADDRESS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"HeapRegistryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FindsRightHeapForOnHeapAddress".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 77)).0, get_type_id_heap_registry_test(), SuiteApiResolver::<HeapRegistryTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), 77), SuiteApiResolver::<HeapRegistryTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(), 77), UniquePtrHeapRegistryTestFindsRightHeapForOnHeapAddressTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<HeapRegistryTestFindsRightHeapForOnHeapAddressTest>, UniquePtrHeapRegistryTestFindsRightHeapForOnHeapAddressTest>(TestFactoryImpl::<HeapRegistryTestFindsRightHeapForOnHeapAddressTest>::new_heap_registry_test_finds_right_heap_for_on_heap_address_test())).0) as *mut TestFactoryBase)
    };
}

impl HeapRegistryTestFindsRightHeapForOnHeapAddressTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapRegistryTest::construct(this as *mut HeapRegistryTest);
        *(this as *mut *const rt::Table) =
            rt::table!(HEAP_REGISTRY_TEST_FINDS_RIGHT_HEAP_FOR_ON_HEAP_ADDRESS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapRegistryTest::destroy(this as *mut HeapRegistryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestFindsRightHeapForOnHeapAddressTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTestFindsRightHeapForOnHeapAddressTest),
    pub delete: unsafe fn(*mut HeapRegistryTestFindsRightHeapForOnHeapAddressTest),
    pub set_up: unsafe fn(*mut HeapRegistryTestFindsRightHeapForOnHeapAddressTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTestFindsRightHeapForOnHeapAddressTest),
    pub test_body: unsafe fn(*mut HeapRegistryTestFindsRightHeapForOnHeapAddressTest),
    pub setup: unsafe fn(*mut HeapRegistryTestFindsRightHeapForOnHeapAddressTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_FINDS_RIGHT_HEAP_FOR_ON_HEAP_ADDRESS_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTestFindsRightHeapForOnHeapAddressTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapRegistryTestFindsRightHeapForOnHeapAddressTestVtable {
        destroy: HeapRegistryTestFindsRightHeapForOnHeapAddressTest::destroy,
        delete: |p0| unsafe {
            HeapRegistryTestFindsRightHeapForOnHeapAddressTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapRegistryTestFindsRightHeapForOnHeapAddressTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
