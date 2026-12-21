// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/external-string-tracker-unittest.cc

use std::ptr;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::HandleScope;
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
use crate::src::api::api::Utils;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::heap_object::{is_external_string_heap_object, is_internalized_string_heap_object};
use crate::src::utils::allocation::{delete_array, str_dup};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals_and_context;
use crate::test_::unittests::heap::heap_utils::{
    ManualEvacuationCandidatesSelectionScope, ManualGCScope, TestWithHeapInternals, WithCppHeap,
    abandon_currently_free_memory,
};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// Adapted from cctest/test-api.cc
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOneByteResource {
    pub base: ExternalOneByteStringResource,
    pub orig_data: Ptr<i8>,
    pub data: Ptr<i8>,
    pub length: usize,
    pub counter: Ptr<i32>,
}

rt::derives!(TestOneByteResource, base: ExternalOneByteStringResource);

impl TestOneByteResource {
    #[inline]
    pub unsafe fn new(data: Ptr<i8>, counter: Ptr<i32>, offset: usize) -> Self {
        let mut this = Self {
            base: ExternalOneByteStringResource::new(),
            orig_data: data,
            data: data.add(offset),
            length: rt::strlen(data).wrapping_sub(offset),
            counter,
        };
        this.vptr = Ptr::new(rt::table!(TEST_ONE_BYTE_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_ONE_BYTE_RESOURCE_VTABLE));
        delete_array(self.orig_data);
        if !self.counter.is_null() {
            *self.counter.m() = (*self.counter).wrapping_add(1);
        }
        ExternalOneByteStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }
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
        type_info: ptr::null(),
        slots: TestOneByteResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const i8 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest, base: TestWithHeapInternalsAndContext);

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest {
    pub unsafe fn test_body(&self) {
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let heap = TestWithHeapInternals::heap(self);
        let backing_store_before = heap.get_external_strin_bytes_for_testing();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let es = Ptr::to(&mut String::new_external_one_byte(
            isolate,
            rt::new_at(
                rt::operator_new(size_of::<TestOneByteResource>()).cast::<TestOneByteResource>(),
                TestOneByteResource::new(str_dup(c"tests are great!".p()), Ptr::null(), 0),
            )
            .cast(),
        ))
        .to_local_checked();
        let backing_store_after = heap.get_external_strin_bytes_for_testing();
        expect_eq_2!(
            Ptr::to(&mut (es.length() as usize)),
            Ptr::to(&mut backing_store_after.wrapping_sub(backing_store_before)),
            usize,
            usize,
            c"static_cast<size_t>(es->Length())",
            c"backing_store_after - backing_store_before",
            c"../../test/unittests/heap/external-string-tracker-unittest.cc",
            72
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExternalStringTrackerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalString_ExternalBackingStoreSizeIncreases".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), 55), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest>(TestFactoryImpl::<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest>::new_external_string_tracker_test_external_string_external_backing_store_size_increases_test())).0).release().cast())
    };
}

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesTestVtable {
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
pub struct ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest, base: TestWithHeapInternalsAndContext);

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let heap = TestWithHeapInternals::heap(self);
        let backing_store_before = heap.get_external_strin_bytes_for_testing();
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            Ptr::to(&mut String::new_external_one_byte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()).cast::<TestOneByteResource>(),
                    TestOneByteResource::new(str_dup(c"tests are great!".p()), Ptr::null(), 0),
                )
                .cast(),
            ))
            .to_local_checked();
        }
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
            TestWithHeapInternals::invoke_atomic_major_gc(self);
        }
        let backing_store_after = heap.get_external_strin_bytes_for_testing();
        expect_eq_2!(
            backing_store_after.p(),
            backing_store_before.p(),
            usize,
            usize,
            c"backing_store_after",
            c"backing_store_before",
            c"../../test/unittests/heap/external-string-tracker-unittest.cc",
            101
        );
    }
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_external_string_tracker_test_external_string_external_backing_store_size_decreases_test_test_info()
{
    *EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExternalStringTrackerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalString_ExternalBackingStoreSizeDecreases".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 77)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), 77), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), 77), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest>(TestFactoryImpl::<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest>::new_external_string_tracker_test_external_string_external_backing_store_size_decreases_test())).0).release().cast())
    };
}

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeDecreasesTestVtable {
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
pub struct ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest, base: TestWithHeapInternalsAndContext);

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.compact.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let heap = TestWithHeapInternals::heap(self);
        abandon_currently_free_memory(heap.old_space().cast());
        let backing_store_before = heap.get_external_strin_bytes_for_testing();
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let es = Ptr::to(&mut String::new_external_one_byte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()).cast::<TestOneByteResource>(),
                    TestOneByteResource::new(str_dup(c"tests are great!".p()), Ptr::null(), 0),
                )
                .cast(),
            ))
            .to_local_checked();
            let esh = Utils::open_direct_handle_string(es.deref());
            let page_before_gc = NormalPage::from_heap_object(esh.deref().base);
            TestWithHeapInternals::force_evacuation_candidate(self, page_before_gc);
            TestWithHeapInternals::invoke_major_gc(self);
            let backing_store_after = heap.get_external_strin_bytes_for_testing();
            expect_eq_2!(
                Ptr::to(&mut (es.length() as usize)),
                Ptr::to(&mut backing_store_after.wrapping_sub(backing_store_before)),
                usize,
                usize,
                c"static_cast<size_t>(es->Length())",
                c"backing_store_after - backing_store_before",
                c"../../test/unittests/heap/external-string-tracker-unittest.cc",
                131
            );
        }
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
            TestWithHeapInternals::invoke_atomic_major_gc(self);
        }
        let backing_store_after = heap.get_external_strin_bytes_for_testing();
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut backing_store_after.wrapping_sub(backing_store_before)),
            u32,
            usize,
            c"0u",
            c"backing_store_after - backing_store_before",
            c"../../test/unittests/heap/external-string-tracker-unittest.cc",
            142
        );
    }
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_external_string_tracker_test_external_string_external_backing_store_size_increases_mark_compact_test_test_info()
 {
    *EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExternalStringTrackerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalString_ExternalBackingStoreSizeIncreasesMarkCompact".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 105)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), 105), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), 105), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest>(TestFactoryImpl::<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest>::new_external_string_tracker_test_external_string_external_backing_store_size_increases_mark_compact_test())).0).release().cast())
    };
}

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesMarkCompactTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest, base: TestWithHeapInternalsAndContext);

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let heap = TestWithHeapInternals::heap(self);
        let backing_store_before = heap.get_external_strin_bytes_for_testing();
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            // Allocate normal string in the new gen.
            let str_ = String::new_from_utf8_literal_with_type::<17, 17>(
                isolate,
                Ptr::new(rt::literal(b"tests are great!\0")),
                NewStringType::Normal,
            );
            expect_eq!(
                Ptr::to(&mut heap.get_external_strin_bytes_for_testing()),
                backing_store_before.p(),
                usize,
                usize,
                c"heap->GetExternalStrinBytesForTesting()",
                c"backing_store_before",
                c"../../test/unittests/heap/external-string-tracker-unittest.cc",
                160
            );
            // Trigger full GC so that the newly allocated string moves to old gen.
            TestWithHeapInternals::invoke_atomic_major_gc(self);
            let success = str_.make_external_isolate_external_one_byte_string_resource(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()).cast::<TestOneByteResource>(),
                    TestOneByteResource::new(str_dup(c"tests are great!".p()), Ptr::null(), 0),
                )
                .cast(),
            );
            expect_true!(success, c"../../test/unittests/heap/external-string-tracker-unittest.cc", c"success", 167);
            expect_eq_2!(
                Ptr::to(&mut (str_.length() as usize)),
                Ptr::to(&mut heap.get_external_strin_bytes_for_testing().wrapping_sub(backing_store_before)),
                usize,
                usize,
                c"static_cast<size_t>(str->Length())",
                c"heap->GetExternalStrinBytesForTesting() - backing_store_before",
                c"../../test/unittests/heap/external-string-tracker-unittest.cc",
                170
            );
        }
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
            TestWithHeapInternals::invoke_atomic_major_gc(self);
        }
        let backing_store_after = heap.get_external_strin_bytes_for_testing();
        expect_eq_2!(
            backing_store_after.p(),
            backing_store_before.p(),
            usize,
            usize,
            c"backing_store_after",
            c"backing_store_before",
            c"../../test/unittests/heap/external-string-tracker-unittest.cc",
            181
        );
    }
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_AFTER_EXTERNALIZATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_external_string_tracker_test_external_string_external_backing_store_size_increases_after_externalization_test_test_info()
 {
    *EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_AFTER_EXTERNALIZATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExternalStringTrackerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalString_ExternalBackingStoreSizeIncreasesAfterExternalization".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 146)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), 146), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), 146), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest>(TestFactoryImpl::<ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest>::new_external_string_tracker_test_external_string_external_backing_store_size_increases_after_externalization_test())).0).release().cast())
    };
}

impl ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_EXTERNAL_BACKING_STORE_SIZE_INCREASES_AFTER_EXTERNALIZATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ExternalStringTrackerTestExternalStringExternalBackingStoreSizeIncreasesAfterExternalizationTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTrackerTestExternalStringPromotedThinStringTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ExternalStringTrackerTestExternalStringPromotedThinStringTest, base: TestWithHeapInternalsAndContext);

impl ExternalStringTrackerTestExternalStringPromotedThinStringTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let factory = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .factory();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        // New external string in the old space.
        let string1 = factory
            .new_external_string_from_one_byte(
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()).cast::<TestOneByteResource>(),
                    TestOneByteResource::new(str_dup(c"tests are great!".p()), Ptr::null(), 0),
                )
                .cast(),
            )
            .to_handle_checked();
        // Internalize external string.
        let isymbol1 = factory.internalize_string_string(string1);
        expect_true!(
            is_internalized_string_heap_object(isymbol1.deref().base),
            c"../../test/unittests/heap/external-string-tracker-unittest.cc",
            c"IsInternalizedString(*isymbol1)",
            202
        );
        expect_true!(
            is_external_string_heap_object(string1.deref().base),
            c"../../test/unittests/heap/external-string-tracker-unittest.cc",
            c"IsExternalString(*string1)",
            203
        );
        expect_false!(
            HeapLayout::in_young_generation_heap_object(isymbol1.deref().base),
            c"../../test/unittests/heap/external-string-tracker-unittest.cc",
            c"HeapLayout::InYoungGeneration(*isymbol1)",
            204
        );
        // Collect thin string. References to the thin string will be updated to
        // point to the actual external string in the old space.
        TestWithHeapInternals::invoke_atomic_minor_gc(self);
    }
}

pub static EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_PROMOTED_THIN_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_external_string_tracker_test_external_string_promoted_thin_string_test_test_info() {
    *EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_PROMOTED_THIN_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ExternalStringTrackerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalString_PromotedThinString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 184)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), 184), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/external-string-tracker-unittest.cc".p(), 184), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrExternalStringTrackerTestExternalStringPromotedThinStringTest>(TestFactoryImpl::<ExternalStringTrackerTestExternalStringPromotedThinStringTest>::new_external_string_tracker_test_external_string_promoted_thin_string_test())).0).release().cast())
    };
}

impl ExternalStringTrackerTestExternalStringPromotedThinStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EXTERNAL_STRING_TRACKER_TEST_EXTERNAL_STRING_PROMOTED_THIN_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: ExternalStringTrackerTestExternalStringPromotedThinStringTestVtable {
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
