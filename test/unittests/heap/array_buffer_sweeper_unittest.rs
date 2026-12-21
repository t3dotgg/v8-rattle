// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/array-buffer-sweeper-unittest.cc

use std::ptr;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferAllocator, BackingStoreInitializationMode};
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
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
use crate::src::base::logging::{check, check_eq, check_ne};
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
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
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn is_tracked_young(heap: Ptr<Heap>, extension: Ptr<ArrayBufferExtension>) -> bool {
    let in_young = heap.array_buffer_sweeper().young().contains_slow(extension);
    let in_old = heap.array_buffer_sweeper().old().contains_slow(extension);
    check!(!(in_young && in_old), c"!(in_young && in_old)");
    in_young
}

pub unsafe fn is_tracked_old(heap: Ptr<Heap>, extension: Ptr<ArrayBufferExtension>) -> bool {
    let in_young = heap.array_buffer_sweeper().young().contains_slow(extension);
    let in_old = heap.array_buffer_sweeper().old().contains_slow(extension);
    check!(!(in_young && in_old), c"!(in_young && in_old)");
    in_old
}

pub unsafe fn is_tracked(heap: Ptr<Heap>, extension: Ptr<ArrayBufferExtension>) -> bool {
    let in_young = heap.array_buffer_sweeper().young().contains_slow(extension);
    let in_old = heap.array_buffer_sweeper().old().contains_slow(extension);
    check!(!(in_young && in_old), c"!(in_young && in_old)");
    in_young || in_old
}

pub unsafe fn is_tracked_js_array_buffer(heap: Ptr<Heap>, buffer: Tagged<JSArrayBuffer>) -> bool {
    is_tracked(heap, buffer.extension())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperUninitializedTest {
    pub base: TestWithPlatformAndHeapInternals,
    pub save_flags: SaveFlags,
}

rt::derives!(ArrayBufferSweeperUninitializedTest, base: TestWithPlatformAndHeapInternals);

impl ArrayBufferSweeperUninitializedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatformAndHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ARRAY_BUFFER_SWEEPER_UNINITIALIZED_TEST_VTABLE));
        self.save_flags.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ARRAY_BUFFER_SWEEPER_UNINITIALIZED_TEST_VTABLE));
        self.save_flags.destroy();
        TestWithPlatformAndHeapInternals::destroy(self);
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
    type_info: ptr::null(),
    slots: ArrayBufferSweeperUninitializedTestVtable {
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

// The following tests make sure that JSArrayBuffer tracking works expected when
// moving the objects through various spaces during GC phases.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferSweeperTestArrayBufferOnlyMCTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ArrayBufferSweeperTestArrayBufferOnlyMCTest, base: TestWithHeapInternalsAndContext);

impl ArrayBufferSweeperTestArrayBufferOnlyMCTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.concurrent_array_buffer_sweeping.set(false);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let extension: Ptr<ArrayBufferExtension>;
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf = Utils::open_direct_handle_array_buffer(ab.deref());
            extension = buf.extension();
            check!(
                (if FlagValues::SINGLE_GENERATION.to_value() {
                    is_tracked_old(TestWithHeapInternals::heap(self), extension)
                } else {
                    is_tracked_young(TestWithHeapInternals::heap(self), extension)
                }),
                c"v8_flags.single_generation ? IsTrackedOld(heap(), extension) : IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::invoke_atomic_major_gc(self);
            check!(is_tracked_old(TestWithHeapInternals::heap(self), extension), c"IsTrackedOld(heap(), extension)");
            TestWithHeapInternals::invoke_atomic_major_gc(self);
            check!(is_tracked_old(TestWithHeapInternals::heap(self), extension), c"IsTrackedOld(heap(), extension)");
        }
        TestWithHeapInternals::invoke_atomic_major_gc(self);
        check!(!is_tracked(TestWithHeapInternals::heap(self), extension), c"!IsTracked(heap(), extension)");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayBuffer_OnlyMC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 68)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 68), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 68), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferSweeperTestArrayBufferOnlyMCTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferOnlyMCTest>::new_array_buffer_sweeper_test_array_buffer_only_mc_test())).0).release().cast())
    };
}

impl ArrayBufferSweeperTestArrayBufferOnlyMCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_ONLY_MC_TEST_VTABLE));
        // The following tests make sure that JSArrayBuffer tracking works expected when
        // moving the objects through various spaces during GC phases.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferOnlyMCTestVtable {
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
pub struct ArrayBufferSweeperTestArrayBufferOnlyScavengeTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ArrayBufferSweeperTestArrayBufferOnlyScavengeTest, base: TestWithHeapInternalsAndContext);

impl ArrayBufferSweeperTestArrayBufferOnlyScavengeTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        if V8_FLAGS.scavenger_chaos_mode.to_value() {
            return;
        }
        V8_FLAGS.concurrent_array_buffer_sweeping.set(false);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let extension: Ptr<ArrayBufferExtension>;
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf = Utils::open_direct_handle_array_buffer(ab.deref());
            extension = buf.extension();
            check!(
                is_tracked_young(TestWithHeapInternals::heap(self), extension),
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::invoke_atomic_minor_gc(self);
            check!(
                is_tracked_young(TestWithHeapInternals::heap(self), extension),
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::invoke_atomic_major_gc(self);
            check!(is_tracked_old(TestWithHeapInternals::heap(self), extension), c"IsTrackedOld(heap(), extension)");
        }
        TestWithHeapInternals::invoke_atomic_major_gc(self);
        check!(!is_tracked(TestWithHeapInternals::heap(self), extension), c"!IsTracked(heap(), extension)");
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_ONLY_SCAVENGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_only_scavenge_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_ONLY_SCAVENGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayBuffer_OnlyScavenge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 92)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 92), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 92), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferSweeperTestArrayBufferOnlyScavengeTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferOnlyScavengeTest>::new_array_buffer_sweeper_test_array_buffer_only_scavenge_test())).0).release().cast())
    };
}

impl ArrayBufferSweeperTestArrayBufferOnlyScavengeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_ONLY_SCAVENGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferOnlyScavengeTestVtable {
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
pub struct ArrayBufferSweeperTestArrayBufferScavengeAndMCTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ArrayBufferSweeperTestArrayBufferScavengeAndMCTest, base: TestWithHeapInternalsAndContext);

impl ArrayBufferSweeperTestArrayBufferScavengeAndMCTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        if V8_FLAGS.scavenger_chaos_mode.to_value() {
            return;
        }
        V8_FLAGS.concurrent_array_buffer_sweeping.set(false);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let extension: Ptr<ArrayBufferExtension>;
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf = Utils::open_direct_handle_array_buffer(ab.deref());
            extension = buf.extension();
            check!(
                is_tracked_young(TestWithHeapInternals::heap(self), extension),
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::invoke_atomic_minor_gc(self);
            check!(
                is_tracked_young(TestWithHeapInternals::heap(self), extension),
                c"IsTrackedYoung(heap(), extension)"
            );
            TestWithHeapInternals::invoke_atomic_major_gc(self);
            check!(is_tracked_old(TestWithHeapInternals::heap(self), extension), c"IsTrackedOld(heap(), extension)");
            TestWithHeapInternals::invoke_atomic_minor_gc(self);
            check!(is_tracked_old(TestWithHeapInternals::heap(self), extension), c"IsTrackedOld(heap(), extension)");
        }
        TestWithHeapInternals::invoke_atomic_minor_gc(self);
        check!(is_tracked_old(TestWithHeapInternals::heap(self), extension), c"IsTrackedOld(heap(), extension)");
        TestWithHeapInternals::invoke_atomic_major_gc(self);
        check!(!is_tracked(TestWithHeapInternals::heap(self), extension), c"!IsTracked(heap(), extension)");
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SCAVENGE_AND_MC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_scavenge_and_mc_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SCAVENGE_AND_MC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayBuffer_ScavengeAndMC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 117)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 117), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 117), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferSweeperTestArrayBufferScavengeAndMCTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferScavengeAndMCTest>::new_array_buffer_sweeper_test_array_buffer_scavenge_and_mc_test())).0).release().cast())
    };
}

impl ArrayBufferSweeperTestArrayBufferScavengeAndMCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SCAVENGE_AND_MC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferScavengeAndMCTestVtable {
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
pub struct ArrayBufferSweeperTestArrayBufferCompactionTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ArrayBufferSweeperTestArrayBufferCompactionTest, base: TestWithHeapInternalsAndContext);

impl ArrayBufferSweeperTestArrayBufferCompactionTest {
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
        V8_FLAGS.concurrent_array_buffer_sweeping.set(false);
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        abandon_currently_free_memory(TestWithHeapInternals::heap(self).old_space().cast());
        rt::scoped!(Global<ArrayBuffer>, ab1_global = Global::<ArrayBuffer>::new());
        let page_before_gc: Ptr<NormalPage>;
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab1 = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf1 = Utils::open_indirect_handle_array_buffer(ab1.deref());
            check!(
                is_tracked_js_array_buffer(TestWithHeapInternals::heap(self), buf1.deref()),
                c"IsTracked(heap(), *buf1)"
            );
            TestWithHeapInternals::invoke_atomic_major_gc(self);
            page_before_gc = NormalPage::from_heap_object(buf1.deref().base);
            TestWithHeapInternals::force_evacuation_candidate(self, page_before_gc);
            check!(
                is_tracked_js_array_buffer(TestWithHeapInternals::heap(self), buf1.deref()),
                c"IsTracked(heap(), *buf1)"
            );
            ab1_global.reset_with_isolate(isolate, ab1.p());
        }
        {
            // We need to invoke GC without stack, otherwise no compaction is
            // performed.
            rt::object!(
                no_stack_scanning =
                    DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
            );
            TestWithHeapInternals::invoke_major_gc(self);
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let buf1 = Utils::open_direct_handle_array_buffer(ab1_global.get(isolate).deref());
        let page_after_gc = NormalPage::from_heap_object(buf1.deref().base);
        check!(
            is_tracked_js_array_buffer(TestWithHeapInternals::heap(self), buf1.deref()),
            c"IsTracked(heap(), *buf1)"
        );
        check_ne!(page_before_gc, page_after_gc, c"page_before_gc != page_after_gc");
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_COMPACTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_compaction_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_COMPACTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayBuffer_Compaction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 146)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 146), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 146), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferSweeperTestArrayBufferCompactionTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferCompactionTest>::new_array_buffer_sweeper_test_array_buffer_compaction_test())).0).release().cast())
    };
}

impl ArrayBufferSweeperTestArrayBufferCompactionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_COMPACTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferCompactionTestVtable {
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
pub struct ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest, base: TestWithHeapInternalsAndContext);

impl ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        V8_FLAGS.concurrent_array_buffer_sweeping.set(false);
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
        let buf = Utils::open_direct_handle_array_buffer(ab.deref());
        {
            let _new_handle_scope = rt::scoped(HandleScope::new(isolate));
            // Allocate another buffer on the same page to force processing a
            // non-empty set of buffers in the last GC.
            let ab2 = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf2 = Utils::open_direct_handle_array_buffer(ab2.deref());
            check!(
                is_tracked_js_array_buffer(TestWithHeapInternals::heap(self), buf.deref()),
                c"IsTracked(heap(), *buf)"
            );
            TestWithHeapInternals::invoke_atomic_minor_gc(self);
            check!(
                is_tracked_js_array_buffer(TestWithHeapInternals::heap(self), buf.deref()),
                c"IsTracked(heap(), *buf)"
            );
            TestWithHeapInternals::invoke_atomic_minor_gc(self);
            check!(
                is_tracked_js_array_buffer(TestWithHeapInternals::heap(self), buf.deref()),
                c"IsTracked(heap(), *buf)"
            );
            check!(
                is_tracked_js_array_buffer(TestWithHeapInternals::heap(self), buf2.deref()),
                c"IsTracked(heap(), *buf2)"
            );
        }
        TestWithHeapInternals::invoke_major_gc(self);
        // |detach| will cause the buffer to be |unregister|ed. Without
        // barriers and proper synchronization this will trigger a data race on
        // TSAN.
        ab.detach_with_key(Local::from_local(Local::new())).check();
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_UNREGISTER_DURING_SWEEP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_unregister_during_sweep_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_UNREGISTER_DURING_SWEEP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayBuffer_UnregisterDuringSweep".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 187)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 187), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 187), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest>::new_array_buffer_sweeper_test_array_buffer_unregister_during_sweep_test())).0).release().cast())
    };
}

impl ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_UNREGISTER_DURING_SWEEP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferUnregisterDuringSweepTestVtable {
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
pub struct ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest, base: TestWithHeapInternalsAndContext);

impl ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        if V8_FLAGS.minor_ms.to_value() {
            return;
        }
        V8_FLAGS.concurrent_array_buffer_sweeping.set(false);
        V8_FLAGS.scavenger_precise_object_pinning.set(false);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        // The test verifies that the marking state is preserved across semispace
        // copy.
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        TestWithHeapInternals::seal_current_objects(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let root = <DirectHandle<FixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Old,
                AllocationHint::new(),
            ),
        );
        {
            let _new_handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf = Utils::open_direct_handle_array_buffer(ab.deref());
            root.set_value(0, TaggedObject::from_tagged_impl(buf.deref().base.base), DEFAULT_MODE); // Buffer that should be promoted as live.
            MutablePage::from_heap_object(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                buf.deref().base,
            )
            .mark_never_evacuate();
        }
        rt::scoped!(VectorFixedArrayHandle, handles = VectorFixedArrayHandle::new());
        // Make the whole page transition from new->old, getting the buffers
        // processed in the sweeper (relying on marking information) instead of
        // processing during newspace evacuation.
        TestWithHeapInternals::fill_current_page(self, TestWithHeapInternals::heap(self).new_space(), handles.p());
        check!(
            is_tracked_js_array_buffer(
                TestWithHeapInternals::heap(self),
                cast::<JSArrayBuffer, Object, _, _>(root.get(0))
            ),
            c"IsTracked(heap(), Cast<JSArrayBuffer>(root->get(0)))"
        );
        {
            // CSS prevent semi space copying in Scavenger.
            rt::object!(
                no_stack_scanning =
                    DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
            );
            TestWithHeapInternals::invoke_atomic_minor_gc(self);
        }
        TestWithHeapInternals::simulate_incremental_marking(self, true);
        TestWithHeapInternals::invoke_atomic_major_gc(self);
        check!(
            is_tracked_js_array_buffer(
                TestWithHeapInternals::heap(self),
                cast::<JSArrayBuffer, Object, _, _>(root.get(0))
            ),
            c"IsTracked(heap(), Cast<JSArrayBuffer>(root->get(0)))"
        );
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_THEN_PAGE_PROMOTION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_semi_space_copy_then_page_promotion_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_THEN_PAGE_PROMOTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayBuffer_SemiSpaceCopyThenPagePromotion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 231)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 231), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 231), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest>::new_array_buffer_sweeper_test_array_buffer_semi_space_copy_then_page_promotion_test())).0).release().cast())
    };
}

impl ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_THEN_PAGE_PROMOTION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferSemiSpaceCopyThenPagePromotionTestVtable {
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
pub struct ArrayBufferSweeperTestArrayBufferPagePromotionTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ArrayBufferSweeperTestArrayBufferPagePromotionTest, base: TestWithHeapInternalsAndContext);

impl ArrayBufferSweeperTestArrayBufferPagePromotionTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() || FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        V8_FLAGS.concurrent_array_buffer_sweeping.set(false);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        // The test verifies that the marking state is preserved across semispace
        // copy.
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        TestWithHeapInternals::seal_current_objects(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let root = <DirectHandle<FixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Old,
                AllocationHint::new(),
            ),
        );
        let extension: Ptr<ArrayBufferExtension>;
        {
            let _new_handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf = Utils::open_direct_handle_array_buffer(ab.deref());
            extension = buf.extension();
            root.set_value(0, TaggedObject::from_tagged_impl(buf.deref().base.base), DEFAULT_MODE); // Buffer that should be promoted as live.
        }
        rt::scoped!(VectorFixedArrayHandle, handles = VectorFixedArrayHandle::new());
        // Create live objects on page such that the whole page gets promoted
        TestWithHeapInternals::fill_current_page(self, TestWithHeapInternals::heap(self).new_space(), handles.p());
        check!(is_tracked_young(TestWithHeapInternals::heap(self), extension), c"IsTrackedYoung(heap(), extension)");
        TestWithHeapInternals::simulate_incremental_marking(self, true);
        TestWithHeapInternals::invoke_atomic_major_gc(self);
        check!(is_tracked_old(TestWithHeapInternals::heap(self), extension), c"IsTrackedOld(heap(), extension)");
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_PAGE_PROMOTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_page_promotion_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_PAGE_PROMOTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayBuffer_PagePromotion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 270)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 270), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 270), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferSweeperTestArrayBufferPagePromotionTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferPagePromotionTest>::new_array_buffer_sweeper_test_array_buffer_page_promotion_test())).0).release().cast())
    };
}

impl ArrayBufferSweeperTestArrayBufferPagePromotionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_PAGE_PROMOTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferPagePromotionTestVtable {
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
pub struct ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest {
    pub base: ArrayBufferSweeperUninitializedTest,
}

rt::derives!(ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest, base: ArrayBufferSweeperUninitializedTest);

impl ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.optimize_for_size.to_value() || FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(manual_gc_scope = ManualGCScope::construct(Ptr::null()));
        // Test allocates JSArrayBuffer on different pages before triggering a
        // full GC that performs the semispace copy. If parallelized, this test
        // ensures proper synchronization in TSAN configurations.
        V8_FLAGS.min_semi_space_size.set((2 * NormalPage::PAGE_SIZE / MB).max(1) as usize);
        rt::object!(create_params = CreateParams::construct());
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        create_params.m().array_buffer_allocator = allocator.get();
        let isolate = Isolate::make(create_params);
        let i_isolate = isolate.cast::<isolate::Isolate>();
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            let heap = i_isolate.heap_mut();
            // Ensure heap is in a clean state.
            invoke_major_gc(i_isolate);
            invoke_major_gc(i_isolate);
            let ab1 = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf1 = Utils::open_direct_handle_array_buffer(ab1.deref());
            self.p().cast::<HeapInternalsBase>().fill_current_page(heap.new_space(), Ptr::null());
            let ab2 = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
            let buf2 = Utils::open_direct_handle_array_buffer(ab2.deref());
            check_ne!(
                NormalPage::from_heap_object(buf1.deref().base),
                NormalPage::from_heap_object(buf2.deref().base),
                c"NormalPage::FromHeapObject(*buf1) != NormalPage::FromHeapObject(*buf2)"
            );
            invoke_atomic_major_gc(i_isolate);
        }
        isolate.dispose();
    }
}

pub static ARRAY_BUFFER_SWEEPER_UNINITIALIZED_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_MULTIPLE_TASKS_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_uninitialized_test_array_buffer_semi_space_copy_multiple_tasks_test_test_info()
{
    *ARRAY_BUFFER_SWEEPER_UNINITIALIZED_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_MULTIPLE_TASKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferSweeperUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayBuffer_SemiSpaceCopyMultipleTasks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 303)).0), get_type_id_array_buffer_sweeper_uninitialized_test(), SuiteApiResolver::<ArrayBufferSweeperUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 303), SuiteApiResolver::<ArrayBufferSweeperUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 303), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest>(TestFactoryImpl::<ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest>::new_array_buffer_sweeper_uninitialized_test_array_buffer_semi_space_copy_multiple_tasks_test())).0).release().cast())
    };
}

impl ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ArrayBufferSweeperUninitializedTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ARRAY_BUFFER_SWEEPER_UNINITIALIZED_TEST_ARRAY_BUFFER_SEMI_SPACE_COPY_MULTIPLE_TASKS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBufferSweeperUninitializedTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ArrayBufferSweeperUninitializedTestArrayBufferSemiSpaceCopyMultipleTasksTestVtable {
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
pub struct ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest, base: TestWithHeapInternalsAndContext);

impl ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let backing_store_before = TestWithHeapInternals::heap(self).array_buffer_sweeper().bytes_for_testing();
        let arraybuffer_size: usize = 117;
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        ArrayBuffer::make_usize(isolate, arraybuffer_size, BackingStoreInitializationMode::ZeroInitialized);
        let backing_store_after = TestWithHeapInternals::heap(self).array_buffer_sweeper().bytes_for_testing();
        check_eq!(
            arraybuffer_size,
            backing_store_after.wrapping_sub(backing_store_before),
            c"kArraybufferSize == backing_store_after - backing_store_before"
        );
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_external_backing_store_size_increases_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayBuffer_ExternalBackingStoreSizeIncreases".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 339)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 339), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 339), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest>::new_array_buffer_sweeper_test_array_buffer_external_backing_store_size_increases_test())).0).release().cast())
    };
}

impl ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesTestVtable {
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
pub struct ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest, base: TestWithHeapInternalsAndContext);

impl ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        V8_FLAGS.concurrent_array_buffer_sweeping.set(false);
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let backing_store_before = TestWithHeapInternals::heap(self).array_buffer_sweeper().bytes_for_testing();
        {
            let arraybuffer_size: usize = 117;
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            ArrayBuffer::make_usize(isolate, arraybuffer_size, BackingStoreInitializationMode::ZeroInitialized);
        }
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        TestWithHeapInternals::invoke_atomic_major_gc(self);
        let backing_store_after = TestWithHeapInternals::heap(self).array_buffer_sweeper().bytes_for_testing();
        check_eq!(
            0,
            backing_store_after.wrapping_sub(backing_store_before),
            c"0u == backing_store_after - backing_store_before"
        );
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_external_backing_store_size_decreases_test_test_info() {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayBuffer_ExternalBackingStoreSizeDecreases".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 356)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 356), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 356), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest>::new_array_buffer_sweeper_test_array_buffer_external_backing_store_size_decreases_test())).0).release().cast())
    };
}

impl ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_DECREASES_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeDecreasesTestVtable {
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
pub struct ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest, base: TestWithHeapInternalsAndContext);

impl ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest {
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
        V8_FLAGS.concurrent_array_buffer_sweeping.set(false);
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        abandon_currently_free_memory(TestWithHeapInternals::heap(self).old_space().cast());
        // We need to invoke GC without stack, otherwise some objects may survive.
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let backing_store_before = TestWithHeapInternals::heap(self).array_buffer_sweeper().bytes_for_testing();
        let arraybuffer_size: usize = 117;
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let ab1 =
                ArrayBuffer::make_usize(isolate, arraybuffer_size, BackingStoreInitializationMode::ZeroInitialized);
            let buf1 = Utils::open_indirect_handle_array_buffer(ab1.deref());
            check!(
                is_tracked_js_array_buffer(TestWithHeapInternals::heap(self), buf1.deref()),
                c"IsTracked(heap(), *buf1)"
            );
            TestWithHeapInternals::invoke_atomic_major_gc(self);
            let page_before_gc = NormalPage::from_heap_object(buf1.deref().base);
            TestWithHeapInternals::force_evacuation_candidate(self, page_before_gc);
            check!(
                is_tracked_js_array_buffer(TestWithHeapInternals::heap(self), buf1.deref()),
                c"IsTracked(heap(), *buf1)"
            );
            TestWithHeapInternals::invoke_major_gc(self);
            let backing_store_after = TestWithHeapInternals::heap(self).array_buffer_sweeper().bytes_for_testing();
            check_eq!(
                arraybuffer_size,
                backing_store_after.wrapping_sub(backing_store_before),
                c"kArraybufferSize == backing_store_after - backing_store_before"
            );
        }
        TestWithHeapInternals::invoke_atomic_major_gc(self);
        let backing_store_after = TestWithHeapInternals::heap(self).array_buffer_sweeper().bytes_for_testing();
        check_eq!(
            0,
            backing_store_after.wrapping_sub(backing_store_before),
            c"0u == backing_store_after - backing_store_before"
        );
    }
}

pub static ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_sweeper_test_array_buffer_external_backing_store_size_increases_mark_compact_test_test_info()
 {
    *ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferSweeperTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayBuffer_ExternalBackingStoreSizeIncreasesMarkCompact".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 377)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 377), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/array-buffer-sweeper-unittest.cc".p(), 377), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest>(TestFactoryImpl::<ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest>::new_array_buffer_sweeper_test_array_buffer_external_backing_store_size_increases_mark_compact_test())).0).release().cast())
    };
}

impl ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ARRAY_BUFFER_SWEEPER_TEST_ARRAY_BUFFER_EXTERNAL_BACKING_STORE_SIZE_INCREASES_MARK_COMPACT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
        type_info: ptr::null(),
        slots: ArrayBufferSweeperTestArrayBufferExternalBackingStoreSizeIncreasesMarkCompactTestVtable {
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
