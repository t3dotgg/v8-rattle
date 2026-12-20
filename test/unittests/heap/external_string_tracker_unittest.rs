// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/external-string-tracker-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResourceBase, NewStringType, SharedMemoryUsageRecorder, String,
};
use crate::lib::memory::{
    UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest,
    UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest,
    UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest,
    UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest,
    UniquePtrExternalStringTrackerTestExternalStringPromotedThinStringTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::objects::heap_object::{is_external_string_heap_object, is_internalized_string_heap_object};
use crate::src::utils::allocation::{delete_array_const, str_dup};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals_and_context;
use crate::test_::unittests::heap::heap_utils::{
    ManualEvacuationCandidatesSelectionScope, ManualGCScope, TestWithHeapInternals, WithCppHeap,
    abandon_currently_free_memory,
};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin,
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

/// Adapted from cctest/test-api.cc
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOneByteResource {
    pub base: ExternalOneByteStringResource,
    pub orig_data: *const i8,
    pub data: *const i8,
    pub length: usize,
    pub counter: *mut i32,
}

impl TestOneByteResource {
    #[inline]
    pub unsafe fn new(data: *const i8, counter: *mut i32, offset: usize) -> Self {
        let mut this = Self {
            base: ExternalOneByteStringResource::new(),
            orig_data: data,
            data: data.add(offset),
            length: rt::strlen(data).wrapping_sub(offset),
            counter,
        };
        this.base.base.vptr = rt::table!(TEST_ONE_BYTE_RESOURCE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(TEST_ONE_BYTE_RESOURCE_VTABLE);
        delete_array_const::<i8>((*this).orig_data);
        if !(*this).counter.is_null() {
            *(*this).counter = (*(*this).counter).wrapping_add(1);
        }
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOneByteResourceVtable {
    pub destroy: unsafe fn(*mut TestOneByteResource),
    pub delete: unsafe fn(*mut TestOneByteResource),
    pub is_cacheable: unsafe fn(*const TestOneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut TestOneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const TestOneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const TestOneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut TestOneByteResource),
    pub lock: unsafe fn(*const TestOneByteResource),
    pub unlock: unsafe fn(*const TestOneByteResource),
    pub data: unsafe fn(*const TestOneByteResource) -> *const i8,
    pub length: unsafe fn(*const TestOneByteResource) -> usize,
}

pub static TEST_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<TestOneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestOneByteResourceVtable {
            destroy: TestOneByteResource::destroy,
            delete: |p0| unsafe {
                TestOneByteResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: TestOneByteResource::data,
            length: TestOneByteResource::length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        let heap = TestWithHeapInternals::heap(this as *const TestWithHeapInternals);
        let backing_store_before = Heap::get_external_strin_bytes_for_testing(heap);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let es = MaybeLocal::<String>::to_local_checked(&mut String::new_external_one_byte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                    TestOneByteResource::new(str_dup(c"tests are great!".as_ptr()), std::ptr::null_mut::<i32>(), 0),
                ) as *mut ExternalOneByteStringResource,
            ));
            let backing_store_after = Heap::get_external_strin_bytes_for_testing(heap);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(es->Length())".as_ptr(),
                    c"backing_store_after - backing_store_before".as_ptr(),
                    &(String::length(Local::<String>::arrow(&raw const es)) as usize),
                    &backing_store_after.wrapping_sub(backing_store_before),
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
                            c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                            72,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ExternalStringTrackerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ExternalString_ExternalBackingStoreSizeIncreases".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 55)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 55), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 55), UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest>, UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest>(TestFactoryImpl::<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest>::new_external_string_tracker_test_external_string_external_backing_store_size_increases_test())).0) as *mut TestFactoryBase)
    };
}

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTestVtable {
    pub destroy: unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest),
    pub delete: unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest),
    pub set_up: unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest),
    pub tear_down: unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest),
    pub test_body: unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest),
    pub setup: unsafe fn(
        *mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_TEST_VTABLE: rt::Const<
    (rt::VTable<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTestVtable {
        destroy: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest::destroy,
        delete: |p0| unsafe {
            ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        let heap = TestWithHeapInternals::heap(this as *const TestWithHeapInternals);
        let backing_store_before = Heap::get_external_strin_bytes_for_testing(heap);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            MaybeLocal::<String>::to_local_checked(&mut String::new_external_one_byte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                    TestOneByteResource::new(str_dup(c"tests are great!".as_ptr()), std::ptr::null_mut::<i32>(), 0),
                ) as *mut ExternalOneByteStringResource,
            ));
        }
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
        }
        let backing_store_after = Heap::get_external_strin_bytes_for_testing(heap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"backing_store_after".as_ptr(),
                c"backing_store_before".as_ptr(),
                &raw const backing_store_after,
                &raw const backing_store_before,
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
                        c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_external_string_tracker_test_external_string_external_backing_store_size_decreases_test_test_info()
{
    *EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ExternalStringTrackerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ExternalString_ExternalBackingStoreSizeDecreases".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 77)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 77), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 77), UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest>, UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest>(TestFactoryImpl::<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest>::new_external_string_tracker_test_external_string_external_backing_store_size_decreases_test())).0) as *mut TestFactoryBase)
    };
}

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTestVtable {
    pub destroy: unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest),
    pub delete: unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest),
    pub set_up: unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest),
    pub tear_down: unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest),
    pub test_body: unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest),
    pub setup: unsafe fn(
        *mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_VTABLE: rt::Const<
    (rt::VTable<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTestVtable {
        destroy: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest::destroy,
        delete: |p0| unsafe {
            ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.compact.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        let heap = TestWithHeapInternals::heap(this as *const TestWithHeapInternals);
        abandon_currently_free_memory(Heap::old_space(heap) as *mut PagedSpace);
        let backing_store_before = Heap::get_external_strin_bytes_for_testing(heap);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let es = MaybeLocal::<String>::to_local_checked(&mut String::new_external_one_byte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                    TestOneByteResource::new(str_dup(c"tests are great!".as_ptr()), std::ptr::null_mut::<i32>(), 0),
                ) as *mut ExternalOneByteStringResource,
            ));
            let esh = Utils::open_direct_handle_string(Local::<String>::deref(&raw const es));
            let page_before_gc = NormalPage::from_heap_object(esh.deref().base);
            TestWithHeapInternals::force_evacuation_candidate(this as *mut TestWithHeapInternals, page_before_gc);
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
            let backing_store_after = Heap::get_external_strin_bytes_for_testing(heap);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(es->Length())".as_ptr(),
                    c"backing_store_after - backing_store_before".as_ptr(),
                    &(String::length(Local::<String>::arrow(&raw const es)) as usize),
                    &backing_store_after.wrapping_sub(backing_store_before),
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
                            c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                            131,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
        }
        let backing_store_after = Heap::get_external_strin_bytes_for_testing(heap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"backing_store_after - backing_store_before".as_ptr(),
                &0,
                &backing_store_after.wrapping_sub(backing_store_before),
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
                        c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_external_string_tracker_test_external_string_external_backing_store_size_increases_mark_compact_test_test_info()
 {
    *EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ExternalStringTrackerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 105)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 105), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 105), UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest>, UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest>(TestFactoryImpl::<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest>::new_external_string_tracker_test_external_string_external_backing_store_size_increases_mark_compact_test())).0) as *mut TestFactoryBase)
    };
}

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(
            EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTestVtable {
    pub destroy:
        unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest),
    pub delete: unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest),
    pub set_up: unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest),
    pub tear_down:
        unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest),
    pub test_body:
        unsafe fn(*mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest),
    pub setup: unsafe fn(
        *mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_VTABLE: rt::Const<(rt::VTable<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTestVtable { destroy: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest::destroy, delete: |p0| unsafe {
        ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        let heap = TestWithHeapInternals::heap(this as *const TestWithHeapInternals);
        let backing_store_before = Heap::get_external_strin_bytes_for_testing(heap);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            // Allocate normal string in the new gen.
            let str_ = String::new_from_utf8_literal_with_type::<17, 17>(
                isolate,
                rt::literal(b"tests are great!\0"),
                NewStringType::Normal,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"heap->GetExternalStrinBytesForTesting()".as_ptr(),
                    c"backing_store_before".as_ptr(),
                    &Heap::get_external_strin_bytes_for_testing(heap),
                    &raw const backing_store_before,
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
                            c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                            160,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Trigger full GC so that the newly allocated string moves to old gen.
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
            let success = String::make_external_isolate_external_one_byte_string_resource(
                Local::<String>::arrow(&raw const str_),
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                    TestOneByteResource::new(str_dup(c"tests are great!".as_ptr()), std::ptr::null_mut::<i32>(), 0),
                ) as *mut ExternalOneByteStringResource,
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(success),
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
                            string_view::of(c"../../test/unittests/heap/external-string-tracker-unittest.cc"),
                            167,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"success".as_ptr(),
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
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(str->Length())".as_ptr(),
                    c"heap->GetExternalStrinBytesForTesting() - backing_store_before".as_ptr(),
                    &(String::length(Local::<String>::arrow(&raw const str_)) as usize),
                    &Heap::get_external_strin_bytes_for_testing(heap).wrapping_sub(backing_store_before),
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
                            c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                            170,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
        }
        let backing_store_after = Heap::get_external_strin_bytes_for_testing(heap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"backing_store_after".as_ptr(),
                c"backing_store_before".as_ptr(),
                &raw const backing_store_after,
                &raw const backing_store_before,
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
                        c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_AFTER_EXTERNALIZATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_external_string_tracker_test_external_string_external_backing_store_size_increases_after_externalization_test_test_info()
 {
    *EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_AFTER_EXTERNALIZATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ExternalStringTrackerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 146)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 146), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(), 146), UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest>, UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest>(TestFactoryImpl::<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest>::new_external_string_tracker_test_external_string_external_backing_store_size_increases_after_externalization_test())).0) as *mut TestFactoryBase)
    };
}

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_AFTER_EXTERNALIZATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTestVtable {
    pub destroy: unsafe fn(
        *mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest,
    ),
    pub delete: unsafe fn(
        *mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest,
    ),
    pub set_up: unsafe fn(
        *mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest,
    ),
    pub tear_down: unsafe fn(
        *mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest,
    ),
    pub test_body: unsafe fn(
        *mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest,
    ),
    pub setup: unsafe fn(
        *mut ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_AFTER_EXTERNALIZATION_TEST_VTABLE: rt::Const<(rt::VTable<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTestVtable { destroy: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest::destroy, delete: |p0| unsafe {
        ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringPromotedThinStringTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ExternalStringTrackerTestExternalStringPromotedThinStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        let factory = isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        ));
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            // New external string in the old space.
            let string1 = Factory::new_external_string_from_one_byte(
                factory,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()) as *mut TestOneByteResource,
                    TestOneByteResource::new(str_dup(c"tests are great!".as_ptr()), std::ptr::null_mut::<i32>(), 0),
                ) as *mut ExternalOneByteStringResource,
            )
            .to_handle_checked();
            // Internalize external string.
            let isymbol1 = Factory::internalize_string_string(factory, string1);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                            isymbol1.deref().base
                        )),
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
                            string_view::of(c"../../test/unittests/heap/external-string-tracker-unittest.cc"),
                            202,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsInternalizedString(*isymbol1)".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(is_external_string_heap_object(
                            string1.deref().base
                        )),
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
                            string_view::of(c"../../test/unittests/heap/external-string-tracker-unittest.cc"),
                            203,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsExternalString(*string1)".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(HeapLayout::in_young_generation_heap_object(
                            isymbol1.deref().base
                        )),
                        expected_result: false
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
                            string_view::of(c"../../test/unittests/heap/external-string-tracker-unittest.cc"),
                            204,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"HeapLayout::InYoungGeneration(*isymbol1)".as_ptr(),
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
            // Collect thin string. References to the thin string will be updated to
            // point to the actual external string in the old space.
            TestWithHeapInternals::invoke_atomic_minor_gc(this as *mut TestWithHeapInternals);
        }
    }
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_PROMOTED_THIN_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_external_string_tracker_test_external_string_promoted_thin_string_test_test_info() {
    *EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_PROMOTED_THIN_STRING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ExternalStringTrackerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ExternalString_PromotedThinString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                184,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/external-string-tracker-unittest.cc".as_ptr(),
                184,
            ),
            UniquePtrExternalStringTrackerTestExternalStringPromotedThinStringTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<ExternalStringTrackerTestExternalStringPromotedThinStringTest>,
                        UniquePtrExternalStringTrackerTestExternalStringPromotedThinStringTest,
                    >(TestFactoryImpl::<
                        ExternalStringTrackerTestExternalStringPromotedThinStringTest,
                    >::new_external_string_tracker_test_external_string_promoted_thin_string_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ExternalStringTrackerTestExternalStringPromotedThinStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_PROMOTED_THIN_STRING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringPromotedThinStringTestVtable {
    pub destroy: unsafe fn(*mut ExternalStringTrackerTestExternalStringPromotedThinStringTest),
    pub delete: unsafe fn(*mut ExternalStringTrackerTestExternalStringPromotedThinStringTest),
    pub set_up: unsafe fn(*mut ExternalStringTrackerTestExternalStringPromotedThinStringTest),
    pub tear_down: unsafe fn(*mut ExternalStringTrackerTestExternalStringPromotedThinStringTest),
    pub test_body: unsafe fn(*mut ExternalStringTrackerTestExternalStringPromotedThinStringTest),
    pub setup: unsafe fn(
        *mut ExternalStringTrackerTestExternalStringPromotedThinStringTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_PROMOTED_THIN_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<ExternalStringTrackerTestExternalStringPromotedThinStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExternalStringTrackerTestExternalStringPromotedThinStringTestVtable {
        destroy: ExternalStringTrackerTestExternalStringPromotedThinStringTest::destroy,
        delete: |p0| unsafe {
            ExternalStringTrackerTestExternalStringPromotedThinStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ExternalStringTrackerTestExternalStringPromotedThinStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
