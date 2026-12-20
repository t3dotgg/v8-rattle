// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/array-buffer-sweeper-unittest.cc

use crate::include::v8_isolate;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferAllocator, BackingStoreInitializationMode};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{CreateParams, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::String;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrArrayBufferSweeperTestArrayBufferCompactionTest,
    UniquePtrArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest,
    UniquePtrArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest,
    UniquePtrArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest,
    UniquePtrArrayBufferSweeperTestArrayBufferOnlyMCTest, UniquePtrArrayBufferSweeperTestArrayBufferOnlyScavengeTest,
    UniquePtrArrayBufferSweeperTestArrayBufferPagePromotionTest,
    UniquePtrArrayBufferSweeperTestArrayBufferScavengeAndMCTest,
    UniquePtrArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest,
    UniquePtrArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest,
    UniquePtrArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::VectorFixedArrayHandle;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq_3, cmp_ne_impl_ptr, v8_fatal};
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::copies::base::logging::cmp_eq_impl_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::array_buffer_sweeper::{ArrayBufferList, ArrayBufferSweeper};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_array_buffer_sweeper_uninitialized_test, get_type_id_test_with_heap_internals_and_context,
};
use crate::test_::unittests::heap::heap_utils::{
    HeapInternalsBase, ManualEvacuationCandidatesSelectionScope, ManualGCScope, TestWithHeapInternals,
    TestWithPlatformAndHeapInternals, WithCppHeap, abandon_currently_free_memory, invoke_atomic_major_gc,
    invoke_major_gc,
};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithInternalIsolateMixinWithCppHeap,
    WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn is_tracked_young(heap: *mut Heap, extension: *mut ArrayBufferExtension) -> bool {
    let in_young =
        ArrayBufferList::contains_slow(ArrayBufferSweeper::young(Heap::array_buffer_sweeper(heap)), extension);
    let in_old = ArrayBufferList::contains_slow(ArrayBufferSweeper::old(Heap::array_buffer_sweeper(heap)), extension);
    check!(!(in_young && in_old), c"!(in_young && in_old)");
    in_young
}

pub unsafe fn is_tracked_old(heap: *mut Heap, extension: *mut ArrayBufferExtension) -> bool {
    let in_young =
        ArrayBufferList::contains_slow(ArrayBufferSweeper::young(Heap::array_buffer_sweeper(heap)), extension);
    let in_old = ArrayBufferList::contains_slow(ArrayBufferSweeper::old(Heap::array_buffer_sweeper(heap)), extension);
    check!(!(in_young && in_old), c"!(in_young && in_old)");
    in_old
}

pub unsafe fn is_tracked(heap: *mut Heap, extension: *mut ArrayBufferExtension) -> bool {
    let in_young =
        ArrayBufferList::contains_slow(ArrayBufferSweeper::young(Heap::array_buffer_sweeper(heap)), extension);
    let in_old = ArrayBufferList::contains_slow(ArrayBufferSweeper::old(Heap::array_buffer_sweeper(heap)), extension);
    check!(!(in_young && in_old), c"!(in_young && in_old)");
    in_young || in_old
}

pub unsafe fn is_tracked_js_array_buffer(heap: *mut Heap, buffer: Tagged<JSArrayBuffer>) -> bool {
    is_tracked(heap, JSArrayBuffer::extension(buffer.arrow()))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperUninitializedTest {
    pub base: TestWithPlatformAndHeapInternals,
    pub save_flags: SaveFlags,
}

impl ArrayBufferSweeperUninitializedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatformAndHeapInternals::construct(this as *mut TestWithPlatformAndHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_BUFFER_SWEEPER_UNINITIALIZED_TEST_VTABLE);
        SaveFlags::construct(&raw mut (*this).save_flags);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_BUFFER_SWEEPER_UNINITIALIZED_TEST_VTABLE);
        SaveFlags::destroy(&raw mut (*this).save_flags);
        TestWithPlatformAndHeapInternals::destroy(this as *mut TestWithPlatformAndHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperUninitializedTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperUninitializedTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperUninitializedTest),
    pub set_up: unsafe fn(*mut ArrayBufferSweeperUninitializedTest),
    pub tear_down: unsafe fn(*mut ArrayBufferSweeperUninitializedTest),
    pub test_body: unsafe fn(*mut ArrayBufferSweeperUninitializedTest),
    pub setup: unsafe fn(*mut ArrayBufferSweeperUninitializedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_SWEEPER_UNINITIALIZED_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperUninitializedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperUninitializedTestVtable {
        destroy: ArrayBufferSweeperUninitializedTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferSweeperUninitializedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// The following tests make sure that JSArrayBuffer tracking works expected when
// moving the objects through various spaces during GC phases.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferOnlyMCTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ArrayBufferSweeperTestArrayBufferOnlyMCTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_array_buffer_sweeping, false);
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
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let extension: *mut ArrayBufferExtension;
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf = Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab));
            extension = JSArrayBuffer::extension(buf.arrow().arrow().arrow());
            check!(
                (if FlagValues::SINGLE_GENERATION.to_bool() {
                    is_tracked_old(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension)
                } else {
                    is_tracked_young(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension)
                }),
                c"v8_flags.single_generation ? IsTrackedOld(heap(), extension) : IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
            check!(
                is_tracked_old(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                c"IsTrackedOld(heap(), extension)"
            );
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
            check!(
                is_tracked_old(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                c"IsTrackedOld(heap(), extension)"
            );
        }
        TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
        check!(
            !is_tracked(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
            c"!IsTracked(heap(), extension)"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ArrayBuffer_OnlyMC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 68)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 68), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 68), UniquePtrArrayBufferSweeperTestArrayBufferOnlyMCTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferSweeperTestArrayBufferOnlyMCTest>, UniquePtrArrayBufferSweeperTestArrayBufferOnlyMCTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferOnlyMCTest>::new_array_buffer_sweeper_test_array_buffer_only_mc_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferSweeperTestArrayBufferOnlyMCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_ONLY_MC_TEST_VTABLE);
        // The following tests make sure that JSArrayBuffer tracking works expected when
        // moving the objects through various spaces during GC phases.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferOnlyMCTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferOnlyMCTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferOnlyMCTest),
    pub set_up: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferOnlyMCTest),
    pub tear_down: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferOnlyMCTest),
    pub test_body: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferOnlyMCTest),
    pub setup: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferOnlyMCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_ONLY_MC_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTestArrayBufferOnlyMCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferOnlyMCTestVtable {
        destroy: ArrayBufferSweeperTestArrayBufferOnlyMCTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferSweeperTestArrayBufferOnlyMCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferSweeperTestArrayBufferOnlyMCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferOnlyScavengeTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ArrayBufferSweeperTestArrayBufferOnlyScavengeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        if V8_FLAGS.scavenger_chaos_mode.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_array_buffer_sweeping, false);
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
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let extension: *mut ArrayBufferExtension;
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf = Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab));
            extension = JSArrayBuffer::extension(buf.arrow().arrow().arrow());
            check!(
                is_tracked_young(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::invoke_atomic_minor_gc(this as *mut TestWithHeapInternals);
            check!(
                is_tracked_young(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
            check!(
                is_tracked_old(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                c"IsTrackedOld(heap(), extension)"
            );
        }
        TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
        check!(
            !is_tracked(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
            c"!IsTracked(heap(), extension)"
        );
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_ONLY_SCAVENGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_only_scavenge_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_ONLY_SCAVENGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ArrayBuffer_OnlyScavenge".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 92)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 92), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 92), UniquePtrArrayBufferSweeperTestArrayBufferOnlyScavengeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferSweeperTestArrayBufferOnlyScavengeTest>, UniquePtrArrayBufferSweeperTestArrayBufferOnlyScavengeTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferOnlyScavengeTest>::new_array_buffer_sweeper_test_array_buffer_only_scavenge_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferSweeperTestArrayBufferOnlyScavengeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_ONLY_SCAVENGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferOnlyScavengeTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferOnlyScavengeTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferOnlyScavengeTest),
    pub set_up: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferOnlyScavengeTest),
    pub tear_down: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferOnlyScavengeTest),
    pub test_body: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferOnlyScavengeTest),
    pub setup: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferOnlyScavengeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_ONLY_SCAVENGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTestArrayBufferOnlyScavengeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferOnlyScavengeTestVtable {
        destroy: ArrayBufferSweeperTestArrayBufferOnlyScavengeTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferSweeperTestArrayBufferOnlyScavengeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferSweeperTestArrayBufferOnlyScavengeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferScavengeAndMCTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ArrayBufferSweeperTestArrayBufferScavengeAndMCTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        if V8_FLAGS.scavenger_chaos_mode.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_array_buffer_sweeping, false);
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
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let extension: *mut ArrayBufferExtension;
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf = Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab));
            extension = JSArrayBuffer::extension(buf.arrow().arrow().arrow());
            check!(
                is_tracked_young(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::invoke_atomic_minor_gc(this as *mut TestWithHeapInternals);
            check!(
                is_tracked_young(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
            check!(
                is_tracked_old(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                c"IsTrackedOld(heap(), extension)"
            );
            TestWithHeapInternals::invoke_atomic_minor_gc(this as *mut TestWithHeapInternals);
            check!(
                is_tracked_old(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                c"IsTrackedOld(heap(), extension)"
            );
        }
        TestWithHeapInternals::invoke_atomic_minor_gc(this as *mut TestWithHeapInternals);
        check!(
            is_tracked_old(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
            c"IsTrackedOld(heap(), extension)"
        );
        TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
        check!(
            !is_tracked(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
            c"!IsTracked(heap(), extension)"
        );
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SCAVENGE_AND_MC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_scavenge_and_mc_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SCAVENGE_AND_MC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ArrayBuffer_ScavengeAndMC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 117)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 117), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 117), UniquePtrArrayBufferSweeperTestArrayBufferScavengeAndMCTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferSweeperTestArrayBufferScavengeAndMCTest>, UniquePtrArrayBufferSweeperTestArrayBufferScavengeAndMCTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferScavengeAndMCTest>::new_array_buffer_sweeper_test_array_buffer_scavenge_and_mc_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferSweeperTestArrayBufferScavengeAndMCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SCAVENGE_AND_MC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferScavengeAndMCTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferScavengeAndMCTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferScavengeAndMCTest),
    pub set_up: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferScavengeAndMCTest),
    pub tear_down: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferScavengeAndMCTest),
    pub test_body: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferScavengeAndMCTest),
    pub setup: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferScavengeAndMCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SCAVENGE_AND_MC_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTestArrayBufferScavengeAndMCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferScavengeAndMCTestVtable {
        destroy: ArrayBufferSweeperTestArrayBufferScavengeAndMCTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferSweeperTestArrayBufferScavengeAndMCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferSweeperTestArrayBufferScavengeAndMCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferCompactionTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ArrayBufferSweeperTestArrayBufferCompactionTest {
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
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_array_buffer_sweeping, false);
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        abandon_currently_free_memory(
            Heap::old_space(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)) as *mut PagedSpace,
        );
        rt::scoped!(Global<ArrayBuffer>, ab1_global = Global::<ArrayBuffer>::new());
        let page_before_gc: *mut NormalPage;
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab1 = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf1 = Utils::open_indirect_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab1));
            check!(
                is_tracked_js_array_buffer(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                    buf1.deref()
                ),
                c"IsTracked(heap(), *buf1)"
            );
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
            page_before_gc = NormalPage::from_heap_object(buf1.deref().base);
            TestWithHeapInternals::force_evacuation_candidate(this as *mut TestWithHeapInternals, page_before_gc);
            check!(
                is_tracked_js_array_buffer(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                    buf1.deref()
                ),
                c"IsTracked(heap(), *buf1)"
            );
            PersistentBase::<ArrayBuffer>::reset_with_isolate(&raw mut ab1_global.base, isolate, &raw const ab1);
        }
        {
            // We need to invoke GC without stack, otherwise no compaction is
            // performed.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
                )
            );
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        }
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let buf1 =
                Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(
                    &PersistentBase::<ArrayBuffer>::get(&raw const ab1_global.base, isolate),
                ));
            let page_after_gc = NormalPage::from_heap_object(buf1.deref().base);
            check!(
                is_tracked_js_array_buffer(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                    buf1.deref()
                ),
                c"IsTracked(heap(), *buf1)"
            );
            let _cmp = cmp_ne_impl_ptr::<NormalPage>(page_before_gc, page_after_gc);
            rt::check!(_cmp, v8_fatal, c"page_before_gc != page_after_gc");
        }
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_COMPACTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_compaction_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_COMPACTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ArrayBuffer_Compaction".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 146)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 146), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 146), UniquePtrArrayBufferSweeperTestArrayBufferCompactionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferSweeperTestArrayBufferCompactionTest>, UniquePtrArrayBufferSweeperTestArrayBufferCompactionTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferCompactionTest>::new_array_buffer_sweeper_test_array_buffer_compaction_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferSweeperTestArrayBufferCompactionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_COMPACTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferCompactionTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferCompactionTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferCompactionTest),
    pub set_up: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferCompactionTest),
    pub tear_down: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferCompactionTest),
    pub test_body: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferCompactionTest),
    pub setup: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferCompactionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_COMPACTION_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTestArrayBufferCompactionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferCompactionTestVtable {
        destroy: ArrayBufferSweeperTestArrayBufferCompactionTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferSweeperTestArrayBufferCompactionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferSweeperTestArrayBufferCompactionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest {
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
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_array_buffer_sweeping, false);
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf = Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab));
            {
                let _new_handle_scope = rt::scoped(HandleScope::new(isolate));
                // Allocate another buffer on the same page to force processing a
                // non-empty set of buffers in the last GC.
                let ab2 = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
                let buf2 = Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab2));
                check!(
                    is_tracked_js_array_buffer(
                        TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                        buf.deref()
                    ),
                    c"IsTracked(heap(), *buf)"
                );
                TestWithHeapInternals::invoke_atomic_minor_gc(this as *mut TestWithHeapInternals);
                check!(
                    is_tracked_js_array_buffer(
                        TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                        buf.deref()
                    ),
                    c"IsTracked(heap(), *buf)"
                );
                TestWithHeapInternals::invoke_atomic_minor_gc(this as *mut TestWithHeapInternals);
                check!(
                    is_tracked_js_array_buffer(
                        TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                        buf.deref()
                    ),
                    c"IsTracked(heap(), *buf)"
                );
                check!(
                    is_tracked_js_array_buffer(
                        TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                        buf2.deref()
                    ),
                    c"IsTracked(heap(), *buf2)"
                );
            }
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
            // |detach| will cause the buffer to be |unregister|ed. Without
            // barriers and proper synchronization this will trigger a data race on
            // TSAN.
            ArrayBuffer::detach_with_key(
                Local::<ArrayBuffer>::arrow(&raw const ab),
                Local::<Value>::from_local(Local::<String>::new()),
            )
            .check();
        }
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_UNREGISTER_DURING_SWEEP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_unregister_during_sweep_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_UNREGISTER_DURING_SWEEP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ArrayBuffer_UnregisterDuringSweep".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 187)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 187), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 187), UniquePtrArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest>, UniquePtrArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest>::new_array_buffer_sweeper_test_array_buffer_unregister_during_sweep_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_UNREGISTER_DURING_SWEEP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest),
    pub set_up: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest),
    pub tear_down: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest),
    pub test_body: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest),
    pub setup: unsafe fn(
        *mut ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_UNREGISTER_DURING_SWEEP_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTestVtable {
        destroy: ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        if V8_FLAGS.minor_ms.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_array_buffer_sweeping, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).scavenger_precise_object_pinning, false);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        // The test verifies that the marking state is preserved across semispace
        // copy.
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        TestWithHeapInternals::seal_current_objects(this as *mut TestWithHeapInternals);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let root = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            {
                let _new_handle_scope = rt::scoped(HandleScope::new(isolate));
                let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
                let buf = Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab));
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    root.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    0,
                    TaggedObject::from_tagged_impl(buf.deref().base.base),
                    DEFAULT_MODE,
                ); // Buffer that should be promoted as live.
                MutablePage::mark_never_evacuate(MutablePage::from_heap_object(
                    WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixin<
                            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                        >,
                    ),
                    buf.deref().base,
                ));
            }
            rt::scoped!(VectorFixedArrayHandle, handles = VectorFixedArrayHandle::new());
            // Make the whole page transition from new->old, getting the buffers
            // processed in the sweeper (relying on marking information) instead of
            // processing during newspace evacuation.
            TestWithHeapInternals::fill_current_page(
                this as *mut TestWithHeapInternals,
                Heap::new_space(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
                &raw mut handles,
            );
            check!(
                is_tracked_js_array_buffer(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                    cast::<TaggedObject, Tagged<JSArrayBuffer>, JSArrayBuffer, Object>(<TaggedArrayBase<
                        FixedArray,
                        Object,
                    >>::get(
                        root.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        0
                    ))
                ),
                c"IsTracked(heap(), Cast<JSArrayBuffer>(root->get(0)))"
            );
            {
                // CSS prevent semi space copying in Scavenger.
                rt::object!(
                    no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                        TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
                    )
                );
                TestWithHeapInternals::invoke_atomic_minor_gc(this as *mut TestWithHeapInternals);
            }
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
            check!(
                is_tracked_js_array_buffer(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                    cast::<TaggedObject, Tagged<JSArrayBuffer>, JSArrayBuffer, Object>(<TaggedArrayBase<
                        FixedArray,
                        Object,
                    >>::get(
                        root.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        0
                    ))
                ),
                c"IsTracked(heap(), Cast<JSArrayBuffer>(root->get(0)))"
            );
        }
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_THEN_PAGE_PROMOTION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_semi_space_copy_then_page_promotion_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_THEN_PAGE_PROMOTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ArrayBuffer_SemiSpaceCopyThenPagePromotion".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 231)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 231), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 231), UniquePtrArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest>, UniquePtrArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest>::new_array_buffer_sweeper_test_array_buffer_semi_space_copy_then_page_promotion_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_THEN_PAGE_PROMOTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest),
    pub set_up: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest),
    pub tear_down: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest),
    pub test_body: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest),
    pub setup: unsafe fn(
        *mut ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_THEN_PAGE_PROMOTION_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTestVtable {
        destroy: ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferPagePromotionTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ArrayBufferSweeperTestArrayBufferPagePromotionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() || FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_array_buffer_sweeping, false);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        // The test verifies that the marking state is preserved across semispace
        // copy.
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        TestWithHeapInternals::seal_current_objects(this as *mut TestWithHeapInternals);
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let root = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            let extension: *mut ArrayBufferExtension;
            {
                let _new_handle_scope = rt::scoped(HandleScope::new(isolate));
                let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
                let buf = Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab));
                extension = JSArrayBuffer::extension(buf.arrow().arrow().arrow());
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    root.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    0,
                    TaggedObject::from_tagged_impl(buf.deref().base.base),
                    DEFAULT_MODE,
                ); // Buffer that should be promoted as live.
            }
            rt::scoped!(VectorFixedArrayHandle, handles = VectorFixedArrayHandle::new());
            // Create live objects on page such that the whole page gets promoted
            TestWithHeapInternals::fill_current_page(
                this as *mut TestWithHeapInternals,
                Heap::new_space(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
                &raw mut handles,
            );
            check!(
                is_tracked_young(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
            check!(
                is_tracked_old(TestWithHeapInternals::heap(this as *const TestWithHeapInternals), extension),
                c"IsTrackedOld(heap(), extension)"
            );
        }
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_PAGE_PROMOTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_page_promotion_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_PAGE_PROMOTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ArrayBuffer_PagePromotion".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 270)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 270), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 270), UniquePtrArrayBufferSweeperTestArrayBufferPagePromotionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferSweeperTestArrayBufferPagePromotionTest>, UniquePtrArrayBufferSweeperTestArrayBufferPagePromotionTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferPagePromotionTest>::new_array_buffer_sweeper_test_array_buffer_page_promotion_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferSweeperTestArrayBufferPagePromotionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_PAGE_PROMOTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferPagePromotionTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferPagePromotionTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferPagePromotionTest),
    pub set_up: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferPagePromotionTest),
    pub tear_down: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferPagePromotionTest),
    pub test_body: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferPagePromotionTest),
    pub setup: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferPagePromotionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_PAGE_PROMOTION_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTestArrayBufferPagePromotionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferPagePromotionTestVtable {
        destroy: ArrayBufferSweeperTestArrayBufferPagePromotionTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferSweeperTestArrayBufferPagePromotionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferSweeperTestArrayBufferPagePromotionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest {
    pub base: ArrayBufferSweeperUninitializedTest,
}

impl ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.optimize_for_size.to_bool() || FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(manual_gc_scope = ManualGCScope::construct(std::ptr::null_mut::<Isolate>()));
        // Test allocates JSArrayBuffer on different pages before triggering a
        // full GC that performs the semispace copy. If parallelized, this test
        // ensures proper synchronization in TSAN configurations.
        FlagValue::<usize>::set(
            &raw mut (*V8_FLAGS.p()).min_semi_space_size,
            (2 * NormalPage::PAGE_SIZE / MB).max(1) as usize,
        );
        rt::object!(create_params = CreateParams::construct());
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_p(ArrayBufferAllocator::new_default_allocator()));
        (*create_params).array_buffer_allocator = allocator.get();
        let isolate = v8_isolate::Isolate::make(create_params);
        let i_isolate = isolate as *mut Isolate;
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            let heap = Isolate::heap_mut(i_isolate);
            // Ensure heap is in a clean state.
            invoke_major_gc(i_isolate);
            invoke_major_gc(i_isolate);
            let ab1 = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf1 = Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab1));
            HeapInternalsBase::fill_current_page(
                this as *mut HeapInternalsBase,
                Heap::new_space(heap),
                std::ptr::null_mut::<VectorFixedArrayHandle>(),
            );
            let ab2 = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf2 = Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab2));
            let _cmp = cmp_ne_impl_ptr::<NormalPage>(
                NormalPage::from_heap_object(buf1.deref().base),
                NormalPage::from_heap_object(buf2.deref().base),
            );
            rt::check!(_cmp, v8_fatal, c"NormalPage::FromHeapObject(*buf1) != NormalPage::FromHeapObject(*buf2)");
            invoke_atomic_major_gc(i_isolate);
        }
        v8_isolate::Isolate::dispose(isolate);
    }
}

pub static ARRAY_BUFFER_SWEEPER_UNINITIALIZED_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_MULTIPLE_TASKS_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_uninitialized_test_array_buffer_semi_space_copy_multiple_tasks_test_test_info()
{
    *ARRAY_BUFFER_SWEEPER_UNINITIALIZED_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_MULTIPLE_TASKS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferSweeperUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ArrayBuffer_SemiSpaceCopyMultipleTasks".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 303)).0, get_type_id_array_buffer_sweeper_uninitialized_test(), SuiteApiResolver::<ArrayBufferSweeperUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 303), SuiteApiResolver::<ArrayBufferSweeperUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 303), UniquePtrArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest>, UniquePtrArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest>(TestFactoryImpl::<ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest>::new_array_buffer_sweeper_uninitialized_test_array_buffer_semi_space_copy_multiple_tasks_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ArrayBufferSweeperUninitializedTest::construct(this as *mut ArrayBufferSweeperUninitializedTest);
        *(this as *mut *const rt::Table) =
            rt::table!(ARRAY_BUFFER_SWEEPER_UNINITIALIZED_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_MULTIPLE_TASKS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ArrayBufferSweeperUninitializedTest::destroy(this as *mut ArrayBufferSweeperUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest),
    pub set_up: unsafe fn(*mut ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest),
    pub tear_down: unsafe fn(*mut ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest),
    pub test_body: unsafe fn(*mut ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest),
    pub setup: unsafe fn(
        *mut ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_SWEEPER_UNINITIALIZED_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_MULTIPLE_TASKS_TEST_VTABLE: rt::Const<
    (rt::VTable<ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTestVtable {
        destroy: ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        let backing_store_before = ArrayBufferSweeper::bytes_for_testing(Heap::array_buffer_sweeper(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        ));
        {
            let arraybuffer_size: usize = 117;
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            ArrayBuffer::make_usize(isolate, arraybuffer_size, BackingStoreInitializationMode::ZeroInitialized);
            let backing_store_after = ArrayBufferSweeper::bytes_for_testing(Heap::array_buffer_sweeper(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            ));
            check_eq_3!(
                arraybuffer_size,
                backing_store_after.wrapping_sub(backing_store_before),
                c"kArraybufferSize == backing_store_after - backing_store_before"
            );
        }
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_external_backing_store_size_increases_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ArrayBuffer_ExternalBackingStoreSizeIncreases".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 339)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 339), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 339), UniquePtrArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest>, UniquePtrArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest>::new_array_buffer_sweeper_test_array_buffer_external_backing_store_size_increases_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest),
    pub set_up: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest),
    pub tear_down: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest),
    pub test_body: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest),
    pub setup: unsafe fn(
        *mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTestVtable {
        destroy: ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_array_buffer_sweeping, false);
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        let backing_store_before = ArrayBufferSweeper::bytes_for_testing(Heap::array_buffer_sweeper(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        ));
        {
            let arraybuffer_size: usize = 117;
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            ArrayBuffer::make_usize(isolate, arraybuffer_size, BackingStoreInitializationMode::ZeroInitialized);
        }
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
        let backing_store_after = ArrayBufferSweeper::bytes_for_testing(Heap::array_buffer_sweeper(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        ));
        let _cmp = cmp_eq_impl_u32(0, backing_store_after.wrapping_sub(backing_store_before));
        rt::check!(_cmp, v8_fatal, c"0u == backing_store_after - backing_store_before");
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_external_backing_store_size_decreases_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ArrayBuffer_ExternalBackingStoreSizeDecreases".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 356)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 356), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 356), UniquePtrArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest>, UniquePtrArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest>::new_array_buffer_sweeper_test_array_buffer_external_backing_store_size_decreases_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest),
    pub set_up: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest),
    pub tear_down: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest),
    pub test_body: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest),
    pub setup: unsafe fn(
        *mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTestVtable {
        destroy: ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest {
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
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_array_buffer_sweeping, false);
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        abandon_currently_free_memory(
            Heap::old_space(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)) as *mut PagedSpace,
        );
        // We need to invoke GC without stack, otherwise some objects may survive.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let backing_store_before = ArrayBufferSweeper::bytes_for_testing(Heap::array_buffer_sweeper(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        ));
        let arraybuffer_size: usize = 117;
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab1 =
                ArrayBuffer::make_usize(isolate, arraybuffer_size, BackingStoreInitializationMode::ZeroInitialized);
            let buf1 = Utils::open_indirect_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab1));
            check!(
                is_tracked_js_array_buffer(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                    buf1.deref()
                ),
                c"IsTracked(heap(), *buf1)"
            );
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
            let page_before_gc = NormalPage::from_heap_object(buf1.deref().base);
            TestWithHeapInternals::force_evacuation_candidate(this as *mut TestWithHeapInternals, page_before_gc);
            check!(
                is_tracked_js_array_buffer(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                    buf1.deref()
                ),
                c"IsTracked(heap(), *buf1)"
            );
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
            let backing_store_after = ArrayBufferSweeper::bytes_for_testing(Heap::array_buffer_sweeper(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            ));
            check_eq_3!(
                arraybuffer_size,
                backing_store_after.wrapping_sub(backing_store_before),
                c"kArraybufferSize == backing_store_after - backing_store_before"
            );
        }
        TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
        let backing_store_after = ArrayBufferSweeper::bytes_for_testing(Heap::array_buffer_sweeper(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        ));
        let _cmp = cmp_eq_impl_u32(0, backing_store_after.wrapping_sub(backing_store_before));
        rt::check!(_cmp, v8_fatal, c"0u == backing_store_after - backing_store_before");
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_external_backing_store_size_increases_mark_compact_test_test_info()
 {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferSweeperTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 377)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 377), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".as_ptr(), 377), UniquePtrArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest>, UniquePtrArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest>::new_array_buffer_sweeper_test_array_buffer_external_backing_store_size_increases_mark_compact_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(
            ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest),
    pub delete: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest),
    pub set_up: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest),
    pub tear_down: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest),
    pub test_body: unsafe fn(*mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest),
    pub setup: unsafe fn(
        *mut ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_VTABLE:
    rt::Const<(rt::VTable<ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTestVtable {
            destroy: ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest::destroy,
            delete: |p0| unsafe {
                ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
