// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/mark-compact-unittest.cc

use std::ptr;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, MaybeLocal};
use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{
    UniquePtrMarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest,
    UniquePtrMarkCompactTestCompactionFullAbortedPageTest,
    UniquePtrMarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest,
    UniquePtrMarkCompactTestCompactionPartiallyAbortedPageTest,
    UniquePtrMarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest,
    UniquePtrMarkCompactTestConcurrentMarkingMarkedBytesTest, UniquePtrMarkCompactTestDoNotEvacuatePinnedPagesTest,
    UniquePtrMarkCompactTestIncrementalMarkingUsingTasksTest, UniquePtrMarkCompactTestMarkCompactCollectorTest,
    UniquePtrMarkCompactTestPromotionTest, UniquePtrMarkCompactTestRegress5829Test, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::VectorFixedArrayHandle;
use crate::src::api::api::Utils;
use crate::src::base::flags::GCFlags;
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::base::vector::Vector;
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, AllocationType, ConcurrencyMode, GarbageCollectionReason, GarbageCollector,
    MAX_REGULAR_HEAP_OBJECT_SIZE, NewJSObjectType, ShouldThrow, StoreOrigin, TAGGED_SIZE,
};
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::heap::{
    CompleteSweepingReason, DisableConservativeStackScanningScopeForTesting, GCFlag, SweepingForcedFinalizationMode,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::live_object_range::LiveObjectRange;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::heap_object::{
    HeapObject, is_fixed_array_heap_object, is_free_space_or_filler, is_js_function, is_js_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_u32_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_heap_internals_and_context, get_type_id_test_with_platform_and_heap_internals,
};
use crate::test_::unittests::heap::heap_utils::{
    HeapInternalsBase, ManualEvacuationCandidatesSelectionScope, ManualGCScope, TestWithHeapInternals,
    TestWithPlatformAndHeapInternals, WithCppHeap, fixed_array_len_from_size,
};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false, assert_true, assert_true_2,
    expect_eq, expect_eq_2, expect_false, expect_false_2, expect_ge_5, expect_ne_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestPromotionTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MarkCompactTestPromotionTest, base: TestWithHeapInternalsAndContext);

impl MarkCompactTestPromotionTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let heap = isolate.heap_mut();
        TestWithHeapInternals::seal_current_objects(self);
        let array_length = fixed_array_len_from_size(MAX_REGULAR_HEAP_OBJECT_SIZE);
        let array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            array_length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // Array should be in the new space.
        expect_true!(
            heap.in_space(array.deref().base, AllocationSpace::NEW_SPACE),
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            c"heap->InSpace(*array, NEW_SPACE)",
            49
        );
        TestWithHeapInternals::invoke_major_gc(self);
        TestWithHeapInternals::invoke_major_gc(self);
        expect_true_2!(
            heap.in_space(array.deref().base, AllocationSpace::OLD_SPACE),
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            c"heap->InSpace(*array, OLD_SPACE)",
            52
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MarkCompactTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Promotion".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/mark-compact-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    35,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".p(),
                35,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".p(),
                35,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMarkCompactTestPromotionTest>(
                    TestFactoryImpl::<MarkCompactTestPromotionTest>::new_mark_compact_test_promotion_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MarkCompactTestPromotionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARK_COMPACT_TEST_PROMOTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestPromotionTestVtable {
    pub destroy: unsafe fn(*mut MarkCompactTestPromotionTest),
    pub delete: unsafe fn(*mut MarkCompactTestPromotionTest),
    pub set_up: unsafe fn(*mut MarkCompactTestPromotionTest),
    pub tear_down: unsafe fn(*mut MarkCompactTestPromotionTest),
    pub test_body: unsafe fn(*mut MarkCompactTestPromotionTest),
    pub setup: unsafe fn(*mut MarkCompactTestPromotionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARK_COMPACT_TEST_PROMOTION_TEST_VTABLE: rt::Const<(rt::VTable<MarkCompactTestPromotionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MarkCompactTestPromotionTestVtable {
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
pub struct MarkCompactTestMarkCompactCollectorTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MarkCompactTestMarkCompactCollectorTest, base: TestWithHeapInternalsAndContext);

impl MarkCompactTestMarkCompactCollectorTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::object!(no_incremental_marking = FlagScope::<bool>::construct(V8_FLAGS.p().incremental_marking.p(), false));
        rt::object!(no_retain_maps = FlagScope::<i32>::construct(V8_FLAGS.p().retain_maps_for_n_gc.p(), 0));
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        let factory = isolate.factory();
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let global = <DirectHandle<JSGlobalObject>>::with_object(isolate.context().global_object(), isolate);
        // call mark-compact when heap is empty
        TestWithHeapInternals::invoke_major_gc(self);
        let mut allocation = AllocationResult::new();
        if !FlagValues::SINGLE_GENERATION.to_value() {
            // keep allocating garbage in new space until it fails
            let arraysize: u32 = 100;
            loop {
                allocation =
                    TestWithHeapInternals::allocate_fixed_array_for_test(self, heap, arraysize, AllocationType::Young);
                if allocation.is_failure() {
                    break;
                }
            }
            TestWithHeapInternals::invoke_minor_gc(self);
            TestWithHeapInternals::allocate_fixed_array_for_test(self, heap, arraysize, AllocationType::Young)
                .to_object_checked();
        }
        // keep allocating maps until it fails
        loop {
            allocation = TestWithHeapInternals::allocate_map_for_test(self, isolate);
            if allocation.is_failure() {
                break;
            }
        }
        TestWithHeapInternals::invoke_major_gc(self);
        TestWithHeapInternals::allocate_map_for_test(self, isolate).to_object_checked();
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            // allocate a garbage
            let func_name =
                <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"theFunction")));
            let function = <DirectHandle<JSFunction>>::from_handle(factory.new_function_for_testing(func_name));
            Object::set_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_global_object(global),
                DirectHandle::from_direct_handle(func_name),
                DirectHandle::from_direct_handle_js_function(function),
                StoreOrigin::MaybeKeyed,
                nothing::<ShouldThrow>(),
            )
            .check();
            factory.new_js_object(function, AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper);
        }
        TestWithHeapInternals::invoke_major_gc(self);
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let func_name =
                <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"theFunction")));
            expect_eq!(
                Ptr::to(&mut just(true)),
                Ptr::to(&mut JSReceiver::has_own_property_name(
                    isolate,
                    DirectHandle::from_direct_handle_js_global_object(global),
                    DirectHandle::from_direct_handle(func_name)
                )),
                Maybe<bool>,
                Maybe<bool>,
                c"Just(true)",
                c"JSReceiver::HasOwnProperty(isolate, global, func_name)",
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                110
            );
            let func_value = DirectHandle::<Object, Handle<Object>>::from_handle(
                Object::get_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_global_object(global),
                    DirectHandle::from_direct_handle(func_name),
                )
                .to_handle_checked_2(),
            );
            assert_true!(
                is_js_function(func_value.deref_object()),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"IsJSFunction(*func_value)",
                113
            );
            let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(func_value);
            let obj = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
                function,
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            let obj_name =
                <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"theObject")));
            Object::set_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_global_object(global),
                DirectHandle::from_direct_handle(obj_name),
                DirectHandle::from_direct_handle_js_object(obj),
                StoreOrigin::MaybeKeyed,
                nothing::<ShouldThrow>(),
            )
            .check();
            let prop_name =
                <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"theSlot")));
            let twenty_three = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(23), isolate);
            Object::set_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_object(obj),
                DirectHandle::from_direct_handle(prop_name),
                DirectHandle::from_direct_handle_smi(twenty_three),
                StoreOrigin::MaybeKeyed,
                nothing::<ShouldThrow>(),
            )
            .check();
        }
        TestWithHeapInternals::invoke_major_gc(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        let obj_name =
            <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"theObject")));
        expect_eq!(
            Ptr::to(&mut just(true)),
            Ptr::to(&mut JSReceiver::has_own_property_name(
                isolate,
                DirectHandle::from_direct_handle_js_global_object(global),
                DirectHandle::from_direct_handle(obj_name)
            )),
            Maybe<bool>,
            Maybe<bool>,
            c"Just(true)",
            c"JSReceiver::HasOwnProperty(isolate, global, obj_name)",
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            130
        );
        let object = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_global_object(global),
                DirectHandle::from_direct_handle(obj_name),
            )
            .to_handle_checked_2(),
        );
        assert_true!(
            is_js_object(object.deref_object()),
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            c"IsJSObject(*object)",
            133
        );
        let prop_name =
            <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"theSlot")));
        expect_eq_2!(
            Ptr::to(
                &mut Object::get_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_object(cast::<JSObject, Object, _, _>(object)),
                    DirectHandle::from_direct_handle(prop_name)
                )
                .to_handle_checked_2()
                .deref_object()
            ),
            Ptr::to(&mut Smi::from_int(23)),
            TaggedObject,
            TaggedSmi,
            c"*Object::GetProperty(isolate, Cast<JSObject>(object), prop_name) .ToHandleChecked()",
            c"Smi::FromInt(23)",
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            137
        );
    }
}

pub static MARK_COMPACT_TEST_MARK_COMPACT_COLLECTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_mark_compact_collector_test_test_info() {
    *MARK_COMPACT_TEST_MARK_COMPACT_COLLECTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkCompactTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkCompactCollector".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 55), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkCompactTestMarkCompactCollectorTest>(TestFactoryImpl::<MarkCompactTestMarkCompactCollectorTest>::new_mark_compact_test_mark_compact_collector_test())).0).release().cast())
    };
}

impl MarkCompactTestMarkCompactCollectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARK_COMPACT_TEST_MARK_COMPACT_COLLECTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestMarkCompactCollectorTestVtable {
    pub destroy: unsafe fn(*mut MarkCompactTestMarkCompactCollectorTest),
    pub delete: unsafe fn(*mut MarkCompactTestMarkCompactCollectorTest),
    pub set_up: unsafe fn(*mut MarkCompactTestMarkCompactCollectorTest),
    pub tear_down: unsafe fn(*mut MarkCompactTestMarkCompactCollectorTest),
    pub test_body: unsafe fn(*mut MarkCompactTestMarkCompactCollectorTest),
    pub setup: unsafe fn(*mut MarkCompactTestMarkCompactCollectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARK_COMPACT_TEST_MARK_COMPACT_COLLECTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTestMarkCompactCollectorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkCompactTestMarkCompactCollectorTestVtable {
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
pub struct MarkCompactTestDoNotEvacuatePinnedPagesTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MarkCompactTestDoNotEvacuatePinnedPagesTest, base: TestWithHeapInternalsAndContext);

impl MarkCompactTestDoNotEvacuatePinnedPagesTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.compact.to_value()
            || !FlagValues::SINGLE_GENERATION.to_value()
            || V8_FLAGS.precise_object_pinning.to_value()
        {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::object!(
            compact_on_every_full_gc = FlagScope::<bool>::construct(V8_FLAGS.p().compact_on_every_full_gc.p(), true)
        );
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
        TestWithHeapInternals::seal_current_objects(self);
        rt::object!(VectorFixedArrayHandle, mut handles => TestWithHeapInternals::create_padding(self, handles.p(), MemoryChunkLayout::allocatable_memory_in_data_page() as i32, AllocationType::Old, MAX_REGULAR_HEAP_OBJECT_SIZE));
        assert_false!(handles.empty(), c"../../test/unittests/heap/mark-compact-unittest.cc", c"handles.empty()", 161);
        let chunk = MemoryChunk::from_heap_object((*handles.front_mut()).deref());
        let page = MutablePage::from_heap_object(isolate, (*handles.front_mut()).deref().base);
        expect_true!(
            heap.in_space((*handles.front_mut()).deref().base, AllocationSpace::OLD_SPACE),
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            c"heap->InSpace(*handles.front(), OLD_SPACE)",
            166
        );
        page.set_is_pinned_for_testing(true);
        TestWithHeapInternals::invoke_major_gc(self);
        heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
        // The pinned flag should prevent the page from moving.
        let begin = handles.begin_mut();
        let end = handles.end_mut();
        while !eq_wrap_iter(begin, end) {
            {
                let object = <DirectHandle<FixedArray>>::from_handle(*begin.deref());
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<MemoryChunk>, Ptr<MemoryChunk>, ()>(c"chunk".p(), c"MemoryChunk::FromHeapObject(*object)".p(), chunk.p(), Ptr::to(&mut MemoryChunk::from_heap_object(object.deref()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/mark-compact-unittest.cc".p(),
                            175,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            begin.inc();
        }
        page.set_is_pinned_for_testing(false);
        TestWithHeapInternals::invoke_major_gc(self);
        heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
        // `compact_on_every_full_gc` ensures that this page is an evacuation
        // candidate, so with the pin flag cleared compaction should now move it.
        let begin_2 = handles.begin_mut();
        let end_2 = handles.end_mut();
        while !eq_wrap_iter(begin_2, end_2) {
            {
                let object = <DirectHandle<FixedArray>>::from_handle(*begin_2.deref());
                expect_ne_2!(
                    chunk.p(),
                    Ptr::to(&mut MemoryChunk::from_heap_object(object.deref())),
                    MemoryChunk,
                    c"chunk",
                    c"MemoryChunk::FromHeapObject(*object)",
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    187
                );
            }
            begin_2.inc();
        }
    }
}

pub static MARK_COMPACT_TEST_DO_NOT_EVACUATE_PINNED_PAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_do_not_evacuate_pinned_pages_test_test_info() {
    *MARK_COMPACT_TEST_DO_NOT_EVACUATE_PINNED_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkCompactTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoNotEvacuatePinnedPages".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 141)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 141), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkCompactTestDoNotEvacuatePinnedPagesTest>(TestFactoryImpl::<MarkCompactTestDoNotEvacuatePinnedPagesTest>::new_mark_compact_test_do_not_evacuate_pinned_pages_test())).0).release().cast())
    };
}

impl MarkCompactTestDoNotEvacuatePinnedPagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARK_COMPACT_TEST_DO_NOT_EVACUATE_PINNED_PAGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestDoNotEvacuatePinnedPagesTestVtable {
    pub destroy: unsafe fn(*mut MarkCompactTestDoNotEvacuatePinnedPagesTest),
    pub delete: unsafe fn(*mut MarkCompactTestDoNotEvacuatePinnedPagesTest),
    pub set_up: unsafe fn(*mut MarkCompactTestDoNotEvacuatePinnedPagesTest),
    pub tear_down: unsafe fn(*mut MarkCompactTestDoNotEvacuatePinnedPagesTest),
    pub test_body: unsafe fn(*mut MarkCompactTestDoNotEvacuatePinnedPagesTest),
    pub setup: unsafe fn(*mut MarkCompactTestDoNotEvacuatePinnedPagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARK_COMPACT_TEST_DO_NOT_EVACUATE_PINNED_PAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTestDoNotEvacuatePinnedPagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkCompactTestDoNotEvacuatePinnedPagesTestVtable {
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
pub struct MarkCompactTestRegress5829Test {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MarkCompactTestRegress5829Test, base: TestWithHeapInternalsAndContext);

impl MarkCompactTestRegress5829Test {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        TestWithHeapInternals::seal_current_objects(self);
        let marking = heap.incremental_marking();
        if heap.sweeping_in_progress() {
            heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
        }
        expect_true!(
            marking.is_marking() || marking.is_stopped(),
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            c"marking->IsMarking() || marking->IsStopped()",
            203
        );
        if marking.is_stopped() {
            heap.start_incremental_marking(
                GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
                GarbageCollector::MARK_COMPACTOR,
                c"missing reason".p(),
            );
        }
        assert_true!(
            marking.is_marking(),
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            c"marking->IsMarking()",
            208
        );
        expect_true!(
            marking.black_allocation(),
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            c"marking->black_allocation()",
            209
        );
        let array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            10,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let old_end = HeapObject::address(&array).wrapping_add(array.size() as usize);
        // Right trim the array without clearing the mark bits.
        array.set_length(9);
        heap.create_filler_object_at(
            old_end.wrapping_sub(TAGGED_SIZE as usize),
            TAGGED_SIZE,
            ClearFreedMemoryMode::new(false),
            optional_2::new(),
        );
        heap.free_main_thread_linear_allocation_areas();
        let page = NormalPage::from_address(HeapObject::address(&array));
        let range = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(page);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            {
                let object_and_size = begin.deref();
                expect_false_2!(
                    is_free_space_or_filler(object_and_size.first),
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    c"IsFreeSpaceOrFiller(object_and_size.first)",
                    220
                );
            }
            begin.inc();
        }
    }
}

pub static MARK_COMPACT_TEST_REGRESS5829_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_regress5829_test_test_info() {
    *MARK_COMPACT_TEST_REGRESS5829_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MarkCompactTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress5829".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/mark-compact-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    191,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".p(),
                191,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".p(),
                191,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMarkCompactTestRegress5829Test>(
                    TestFactoryImpl::<MarkCompactTestRegress5829Test>::new_mark_compact_test_regress5829_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MarkCompactTestRegress5829Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARK_COMPACT_TEST_REGRESS5829_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestRegress5829TestVtable {
    pub destroy: unsafe fn(*mut MarkCompactTestRegress5829Test),
    pub delete: unsafe fn(*mut MarkCompactTestRegress5829Test),
    pub set_up: unsafe fn(*mut MarkCompactTestRegress5829Test),
    pub tear_down: unsafe fn(*mut MarkCompactTestRegress5829Test),
    pub test_body: unsafe fn(*mut MarkCompactTestRegress5829Test),
    pub setup: unsafe fn(*mut MarkCompactTestRegress5829Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARK_COMPACT_TEST_REGRESS5829_TEST_VTABLE: rt::Const<(rt::VTable<MarkCompactTestRegress5829TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MarkCompactTestRegress5829TestVtable {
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
pub struct MarkCompactTestIncrementalMarkingUsingTasksTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MarkCompactTestIncrementalMarkingUsingTasksTest, base: TestWithHeapInternalsAndContext);

impl MarkCompactTestIncrementalMarkingUsingTasksTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        rt::object!(
            scope_stress_concurrent_allocation =
                FlagScope::<bool>::construct(V8_FLAGS.p().stress_concurrent_allocation.p(), false)
        );
        rt::object!(
            scope_stress_incremental_marking =
                FlagScope::<bool>::construct(V8_FLAGS.p().stress_incremental_marking.p(), false)
        );
        let marking = TestWithHeapInternals::heap(self).incremental_marking();
        if marking.is_marking() {
            TestWithHeapInternals::invoke_atomic_major_gc(self);
        }
        TestWithHeapInternals::simulate_full_space(TestWithHeapInternals::heap(self).old_space().cast());
        expect_true!(
            marking.is_stopped(),
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            c"marking->IsStopped()",
            234
        );
        TestWithHeapInternals::heap(self).start_incremental_marking(
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".p(),
        );
        expect_true!(
            marking.is_major_marking(),
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            c"marking->IsMajorMarking()",
            238
        );
        while marking.is_major_marking() {
            assert_true_2!(
                pump_message_loop(
                    V8::get_current_platform(),
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self
                    ),
                    MessageLoopBehavior::DoNotWait
                ),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"v8::platform::PumpMessageLoop(V8::GetCurrentPlatform(), v8_isolate())",
                241
            );
        }
        expect_true_2!(
            marking.is_stopped(),
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            c"marking->IsStopped()",
            243
        );
    }
}

pub static MARK_COMPACT_TEST_INCREMENTAL_MARKING_USING_TASKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_incremental_marking_using_tasks_test_test_info() {
    *MARK_COMPACT_TEST_INCREMENTAL_MARKING_USING_TASKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkCompactTest".p(), rt::zeroed!(allocator<i8>))).0), c"IncrementalMarkingUsingTasks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 224)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 224), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 224), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkCompactTestIncrementalMarkingUsingTasksTest>(TestFactoryImpl::<MarkCompactTestIncrementalMarkingUsingTasksTest>::new_mark_compact_test_incremental_marking_using_tasks_test())).0).release().cast())
    };
}

impl MarkCompactTestIncrementalMarkingUsingTasksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARK_COMPACT_TEST_INCREMENTAL_MARKING_USING_TASKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestIncrementalMarkingUsingTasksTestVtable {
    pub destroy: unsafe fn(*mut MarkCompactTestIncrementalMarkingUsingTasksTest),
    pub delete: unsafe fn(*mut MarkCompactTestIncrementalMarkingUsingTasksTest),
    pub set_up: unsafe fn(*mut MarkCompactTestIncrementalMarkingUsingTasksTest),
    pub tear_down: unsafe fn(*mut MarkCompactTestIncrementalMarkingUsingTasksTest),
    pub test_body: unsafe fn(*mut MarkCompactTestIncrementalMarkingUsingTasksTest),
    pub setup: unsafe fn(*mut MarkCompactTestIncrementalMarkingUsingTasksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARK_COMPACT_TEST_INCREMENTAL_MARKING_USING_TASKS_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTestIncrementalMarkingUsingTasksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkCompactTestIncrementalMarkingUsingTasksTestVtable {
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
pub struct MarkCompactTestConcurrentMarkingMarkedBytesTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MarkCompactTestConcurrentMarkingMarkedBytesTest, base: TestWithHeapInternalsAndContext);

impl MarkCompactTestConcurrentMarkingMarkedBytesTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() || !V8_FLAGS.concurrent_marking.to_value() {
            return;
        }
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        let _sc = rt::scoped(handles::HandleScope::new(isolate));
        let root = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            1000000,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        TestWithHeapInternals::invoke_major_gc(self);
        if !heap.incremental_marking().is_stopped() {
            return;
        }
        // Store array in Global such that it is part of the root set when
        // starting incremental marking.
        let _global_root = rt::scoped(Global::with_isolate(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Utils::to_local_object(cast::<Object, FixedArray, _, _>(root)),
        ));
        TestWithHeapInternals::simulate_incremental_marking(self, false);
        // Ensure that objects are published to the global marking worklist such that
        // the concurrent markers can pick it up.
        heap.mark_compact_collector().local_marking_worklists().publish();
        heap.concurrent_marking().join_job_for_testing();
        expect_ge_5!(
            Ptr::to(&mut heap.concurrent_marking().total_marked_bytes()),
            Ptr::to(&mut (root.size() as usize)),
            c"heap->concurrent_marking()->TotalMarkedBytes()",
            c"static_cast<size_t>(root->Size())",
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            266
        );
    }
}

pub static MARK_COMPACT_TEST_CONCURRENT_MARKING_MARKED_BYTES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_concurrent_marking_marked_bytes_test_test_info() {
    *MARK_COMPACT_TEST_CONCURRENT_MARKING_MARKED_BYTES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkCompactTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentMarkingMarkedBytes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 246)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 246), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 246), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkCompactTestConcurrentMarkingMarkedBytesTest>(TestFactoryImpl::<MarkCompactTestConcurrentMarkingMarkedBytesTest>::new_mark_compact_test_concurrent_marking_marked_bytes_test())).0).release().cast())
    };
}

impl MarkCompactTestConcurrentMarkingMarkedBytesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARK_COMPACT_TEST_CONCURRENT_MARKING_MARKED_BYTES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestConcurrentMarkingMarkedBytesTestVtable {
    pub destroy: unsafe fn(*mut MarkCompactTestConcurrentMarkingMarkedBytesTest),
    pub delete: unsafe fn(*mut MarkCompactTestConcurrentMarkingMarkedBytesTest),
    pub set_up: unsafe fn(*mut MarkCompactTestConcurrentMarkingMarkedBytesTest),
    pub tear_down: unsafe fn(*mut MarkCompactTestConcurrentMarkingMarkedBytesTest),
    pub test_body: unsafe fn(*mut MarkCompactTestConcurrentMarkingMarkedBytesTest),
    pub setup: unsafe fn(*mut MarkCompactTestConcurrentMarkingMarkedBytesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARK_COMPACT_TEST_CONCURRENT_MARKING_MARKED_BYTES_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTestConcurrentMarkingMarkedBytesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkCompactTestConcurrentMarkingMarkedBytesTestVtable {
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
pub struct MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest {
    pub base: TestWithPlatformAndHeapInternals,
}

rt::derives!(MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest, base: TestWithPlatformAndHeapInternals);

impl MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() || !V8_FLAGS.concurrent_marking.to_value() {
            return;
        }
        // Create and dispose a standalone Isolate directly because IsolateWrapper
        // pumps the message loop before Dispose(), which would finish marking early.
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = allocator.get();
        let isolate = Isolate::make(create_params);
        {
            let i_isolate = isolate.cast::<isolate::Isolate>();
            let factory = i_isolate.factory();
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            )
            .enter();
            for _ in 0..10000i32 {
                factory.new_js_weak_map();
            }
            let heap = i_isolate.heap_mut();
            self.p().cast::<HeapInternalsBase>().simulate_incremental_marking(heap, false);
        }
        isolate.dispose();
    }
}

pub static MARK_COMPACT_PLATFORM_TEST_CONCURRENT_MARKING_STOPPED_ON_TEARDOWN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_mark_compact_platform_test_concurrent_marking_stopped_on_teardown_test_test_info() {
    *MARK_COMPACT_PLATFORM_TEST_CONCURRENT_MARKING_STOPPED_ON_TEARDOWN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkCompactPlatformTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentMarkingStoppedOnTeardown".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 269)).0), get_type_id_test_with_platform_and_heap_internals(), SuiteApiResolver::<TestWithPlatformAndHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 269), SuiteApiResolver::<TestWithPlatformAndHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 269), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest>(TestFactoryImpl::<MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest>::new_mark_compact_platform_test_concurrent_marking_stopped_on_teardown_test())).0).release().cast())
    };
}

impl MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatformAndHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARK_COMPACT_PLATFORM_TEST_CONCURRENT_MARKING_STOPPED_ON_TEARDOWN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatformAndHeapInternals::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTestVtable {
    pub destroy: unsafe fn(*mut MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest),
    pub delete: unsafe fn(*mut MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest),
    pub set_up: unsafe fn(*mut MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest),
    pub tear_down: unsafe fn(*mut MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest),
    pub test_body: unsafe fn(*mut MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest),
    pub setup: unsafe fn(
        *mut MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARK_COMPACT_PLATFORM_TEST_CONCURRENT_MARKING_STOPPED_ON_TEARDOWN_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTestVtable {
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

pub unsafe fn check_invariants_of_aborted_page(page: Ptr<NormalPage>) {
    // Check invariants:
    // 1) Markbits are cleared
    // 2) The page is not marked as evacuation candidate anymore
    // 3) The page is not marked as aborted compaction anymore.
    expect_true!(
        page.marking_bitmap_mut().is_clean(),
        c"../../test/unittests/heap/mark-compact-unittest.cc",
        c"page->marking_bitmap()->IsClean()",
        306
    );
    expect_false!(
        page.is_evacuation_candidate(),
        c"../../test/unittests/heap/mark-compact-unittest.cc",
        c"page->is_evacuation_candidate()",
        307
    );
    expect_false_2!(
        page.evacuation_was_aborted(),
        c"../../test/unittests/heap/mark-compact-unittest.cc",
        c"page->evacuation_was_aborted()",
        308
    );
}

pub unsafe fn check_all_objects_on_page(handles: Ptr<VectorFixedArrayHandle>, page: Ptr<NormalPage>) {
    let begin = handles.begin();
    let end = handles.end();
    while !eq_wrap_iter(begin, end) {
        {
            let fixed_array = <DirectHandle<FixedArray>>::from_handle(*begin.deref());
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<NormalPage>, Ptr<NormalPage>, ()>(c"NormalPage::FromHeapObject(*fixed_array)".p(), c"page".p(), Ptr::to(&mut NormalPage::from_heap_object(fixed_array.deref().base)), page.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/mark-compact-unittest.cc".p(),
                        314,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        begin.inc();
    }
}

pub unsafe fn get_object_size(objects_per_page: i32) -> i32 {
    let allocatable = MemoryChunkLayout::allocatable_memory_in_data_page() as i32;
    // Make sure that object_size is a multiple of TAGGED_SIZE.
    let object_size: i32 = rt::div(allocatable / TAGGED_SIZE, objects_per_page).wrapping_mul(TAGGED_SIZE);
    MAX_REGULAR_HEAP_OBJECT_SIZE.min(object_size)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionFullAbortedPageTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MarkCompactTestCompactionFullAbortedPageTest, base: TestWithHeapInternalsAndContext);

impl MarkCompactTestCompactionFullAbortedPageTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.compact.to_value() {
            return;
        }
        // Test the scenario where we reach OOM during compaction and the whole page
        // is aborted.

        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let reset_oom = MarkCompactTestCompactionFullAbortedPageTestTestBodyClosure { _empty: 0 };
        heap.add_near_heap_limit_callback(reset_oom.to_fn(), self.p().cast());
        {
            let _scope1 = rt::scoped(handles::HandleScope::new(isolate));
            TestWithHeapInternals::seal_current_objects(self);
            let _scope2 = rt::scoped(handles::HandleScope::new(isolate));
            assert_true!(
                heap.old_space().try_expand(heap.main_thread_local_heap(), AllocationOrigin::Runtime),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)",
                354
            );
            rt::object!(VectorFixedArrayHandle, mut compaction_page_handles => TestWithHeapInternals::create_padding(self, compaction_page_handles.p(), MemoryChunkLayout::allocatable_memory_in_data_page() as i32, AllocationType::Old, MAX_REGULAR_HEAP_OBJECT_SIZE));
            assert_false!(
                compaction_page_handles.empty(),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"compaction_page_handles.empty()",
                358
            );
            let to_be_aborted_page = NormalPage::from_heap_object((*compaction_page_handles.front_mut()).deref().base);
            to_be_aborted_page.set_forced_evacuation_candidate_for_testing(true);
            check_all_objects_on_page(compaction_page_handles.p(), to_be_aborted_page);
            TestWithHeapInternals::set_force_oom(self, true);
            TestWithHeapInternals::invoke_major_gc(self);
            heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
            // Check that all handles still point to the same page, i.e., compaction
            // has been aborted on the page.
            let begin = compaction_page_handles.begin_mut();
            let end = compaction_page_handles.end_mut();
            while !eq_wrap_iter(begin, end) {
                {
                    let object = <DirectHandle<FixedArray>>::from_handle(*begin.deref());
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<NormalPage>, Ptr<NormalPage>, ()>(c"to_be_aborted_page".p(), c"NormalPage::FromHeapObject(*object)".p(), to_be_aborted_page.p(), Ptr::to(&mut NormalPage::from_heap_object(object.deref().base))));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/heap/mark-compact-unittest.cc".p(),
                                373,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                begin.inc();
            }
            check_invariants_of_aborted_page(to_be_aborted_page);
        }
        heap.remove_near_heap_limit_callback(reset_oom.to_fn(), 0);
    }
}

pub static MARK_COMPACT_TEST_COMPACTION_FULL_ABORTED_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_compaction_full_aborted_page_test_test_info() {
    *MARK_COMPACT_TEST_COMPACTION_FULL_ABORTED_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkCompactTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompactionFullAbortedPage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 329)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 329), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 329), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkCompactTestCompactionFullAbortedPageTest>(TestFactoryImpl::<MarkCompactTestCompactionFullAbortedPageTest>::new_mark_compact_test_compaction_full_aborted_page_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionFullAbortedPageTestTestBodyClosure {
    pub _empty: u8,
}

impl MarkCompactTestCompactionFullAbortedPageTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(data: Ptr<rt::c_void>, limit: usize, p3: usize) -> usize {
        rt::zeroed!(Self).call(data, limit, p3)
    }

    pub unsafe fn __invoke_plain(p0: *mut rt::c_void, p1: usize, p2: usize) -> usize {
        Self::__invoke(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(&self, data: Ptr<rt::c_void>, limit: usize, p3: usize) -> usize {
        data.cast::<TestWithHeapInternals>().set_force_oom(false);
        limit
    }
}

impl MarkCompactTestCompactionFullAbortedPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARK_COMPACT_TEST_COMPACTION_FULL_ABORTED_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionFullAbortedPageTestVtable {
    pub destroy: unsafe fn(*mut MarkCompactTestCompactionFullAbortedPageTest),
    pub delete: unsafe fn(*mut MarkCompactTestCompactionFullAbortedPageTest),
    pub set_up: unsafe fn(*mut MarkCompactTestCompactionFullAbortedPageTest),
    pub tear_down: unsafe fn(*mut MarkCompactTestCompactionFullAbortedPageTest),
    pub test_body: unsafe fn(*mut MarkCompactTestCompactionFullAbortedPageTest),
    pub setup: unsafe fn(*mut MarkCompactTestCompactionFullAbortedPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARK_COMPACT_TEST_COMPACTION_FULL_ABORTED_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTestCompactionFullAbortedPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkCompactTestCompactionFullAbortedPageTestVtable {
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
pub struct MarkCompactTestCompactionPartiallyAbortedPageTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MarkCompactTestCompactionPartiallyAbortedPageTest, base: TestWithHeapInternalsAndContext);

impl MarkCompactTestCompactionPartiallyAbortedPageTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.compact.to_value() {
            return;
        }
        // Test the scenario where we reach OOM during compaction and parts of the
        // page have already been migrated to a new one.

        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let objects_per_page: i32 = 10;
        let object_size = get_object_size(objects_per_page);
        let reset_oom = MarkCompactTestCompactionPartiallyAbortedPageTestTestBodyClosure { _empty: 0 };
        heap.add_near_heap_limit_callback(reset_oom.to_fn(), self.p().cast());
        {
            let _scope1 = rt::scoped(handles::HandleScope::new(isolate));
            TestWithHeapInternals::seal_current_objects(self);
            let _scope2 = rt::scoped(handles::HandleScope::new(isolate));
            // Fill another page with objects of size {object_size} (last one is
            // properly adjusted).
            assert_true!(
                heap.old_space().try_expand(heap.main_thread_local_heap(), AllocationOrigin::Runtime),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)",
                412
            );
            rt::object!(VectorFixedArrayHandle, mut compaction_page_handles => TestWithHeapInternals::create_padding(self, compaction_page_handles.p(), MemoryChunkLayout::allocatable_memory_in_data_page() as i32, AllocationType::Old, object_size));
            assert_false!(
                compaction_page_handles.empty(),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"compaction_page_handles.empty()",
                416
            );
            let to_be_aborted_page = NormalPage::from_heap_object((*compaction_page_handles.front_mut()).deref().base);
            to_be_aborted_page.set_forced_evacuation_candidate_for_testing(true);
            check_all_objects_on_page(compaction_page_handles.p(), to_be_aborted_page);
            // Add another page that is filled with {num_objects} objects of size
            // {object_size}.
            let _scope3 = rt::scoped(handles::HandleScope::new(isolate));
            assert_true!(
                heap.old_space().try_expand(heap.main_thread_local_heap(), AllocationOrigin::Runtime),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)",
                427
            );
            let num_objects: i32 = 3;
            rt::object!(VectorFixedArrayHandle, mut page_to_fill_handles => TestWithHeapInternals::create_padding(self, page_to_fill_handles.p(), object_size.wrapping_mul(num_objects), AllocationType::Old, object_size));
            assert_false!(
                page_to_fill_handles.empty(),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"page_to_fill_handles.empty()",
                431
            );
            let page_to_fill = NormalPage::from_address(page_to_fill_handles.front_mut().address());
            TestWithHeapInternals::set_force_oom(self, true);
            TestWithHeapInternals::invoke_major_gc(self);
            heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
            let mut migration_aborted = false;
            let begin = compaction_page_handles.begin_mut();
            let end = compaction_page_handles.end_mut();
            while !eq_wrap_iter(begin, end) {
                let object = <DirectHandle<FixedArray>>::from_handle(*begin.deref());
                // Once compaction has been aborted, all following objects still have
                // to be on the initial page.
                expect_true!(
                    !migration_aborted || NormalPage::from_heap_object(object.deref().base) == to_be_aborted_page,
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    c"!migration_aborted || (NormalPage::FromHeapObject(*object) == to_be_aborted_page)",
                    447
                );
                if NormalPage::from_heap_object(object.deref().base) == to_be_aborted_page {
                    // This object has not been migrated.
                    migration_aborted = true;
                } else {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<NormalPage>, Ptr<NormalPage>, ()>(c"NormalPage::FromHeapObject(*object)".p(), c"page_to_fill".p(), Ptr::to(&mut NormalPage::from_heap_object(object.deref().base)), page_to_fill.p()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/heap/mark-compact-unittest.cc".p(),
                                452,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                begin.inc();
            }
            // Check that we actually created a scenario with a partially aborted
            // page.
            expect_true!(
                migration_aborted,
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"migration_aborted",
                457
            );
            check_invariants_of_aborted_page(to_be_aborted_page);
        }
        heap.remove_near_heap_limit_callback(reset_oom.to_fn(), 0);
    }
}

pub static MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_compaction_partially_aborted_page_test_test_info() {
    *MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkCompactTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompactionPartiallyAbortedPage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 381)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 381), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 381), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkCompactTestCompactionPartiallyAbortedPageTest>(TestFactoryImpl::<MarkCompactTestCompactionPartiallyAbortedPageTest>::new_mark_compact_test_compaction_partially_aborted_page_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionPartiallyAbortedPageTestTestBodyClosure {
    pub _empty: u8,
}

impl MarkCompactTestCompactionPartiallyAbortedPageTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(data: Ptr<rt::c_void>, limit: usize, p3: usize) -> usize {
        rt::zeroed!(Self).call(data, limit, p3)
    }

    pub unsafe fn __invoke_plain(p0: *mut rt::c_void, p1: usize, p2: usize) -> usize {
        Self::__invoke(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(&self, data: Ptr<rt::c_void>, limit: usize, p3: usize) -> usize {
        data.cast::<TestWithHeapInternals>().set_force_oom(false);
        limit
    }
}

impl MarkCompactTestCompactionPartiallyAbortedPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionPartiallyAbortedPageTestVtable {
    pub destroy: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageTest),
    pub delete: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageTest),
    pub set_up: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageTest),
    pub tear_down: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageTest),
    pub test_body: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageTest),
    pub setup: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTestCompactionPartiallyAbortedPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkCompactTestCompactionPartiallyAbortedPageTestVtable {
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
pub struct MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest, base: TestWithHeapInternalsAndContext);

impl MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.compact.to_value() {
            return;
        }
        // Test the scenario where we reach OOM during compaction and parts of the
        // page have already been migrated to a new one. Objects on the aborted page
        // are linked together. This test makes sure that intra-aborted page pointers
        // get properly updated.

        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let objects_per_page: i32 = 10;
        let object_size = get_object_size(objects_per_page);
        let reset_oom =
            MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTestTestBodyClosure { _empty: 0 };
        heap.add_near_heap_limit_callback(reset_oom.to_fn(), self.p().cast());
        {
            let _scope1 = rt::scoped(handles::HandleScope::new(isolate));
            let root_array = isolate.factory().new_fixed_array(10, AllocationType::Old, AllocationHint::new());
            TestWithHeapInternals::seal_current_objects(self);
            let to_be_aborted_page: Ptr<NormalPage>;
            {
                let _temporary_scope = rt::scoped(handles::HandleScope::new(isolate));
                // Fill a fresh page with objects of size {object_size} (last one is
                // properly adjusted).
                assert_true!(
                    heap.old_space().try_expand(heap.main_thread_local_heap(), AllocationOrigin::Runtime),
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)",
                    501
                );
                rt::object!(VectorFixedArrayHandle, mut compaction_page_handles => TestWithHeapInternals::create_padding(self, compaction_page_handles.p(), MemoryChunkLayout::allocatable_memory_in_data_page() as i32, AllocationType::Old, object_size));
                assert_false!(
                    compaction_page_handles.empty(),
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    c"compaction_page_handles.empty()",
                    505
                );
                to_be_aborted_page = NormalPage::from_heap_object((*compaction_page_handles.front_mut()).deref().base);
                to_be_aborted_page.set_forced_evacuation_candidate_for_testing(true);
                let mut i = compaction_page_handles.size().wrapping_sub(1);
                while i > 0 {
                    compaction_page_handles.index_mut(i).set_value(
                        0,
                        TaggedObject::from_tagged_impl((*compaction_page_handles.index_mut(i - 1)).deref().base.base),
                        DEFAULT_MODE,
                    );
                    i -= 1;
                }
                root_array.set_value(
                    0,
                    TaggedObject::from_tagged_impl((*compaction_page_handles.back_mut()).deref().base.base),
                    DEFAULT_MODE,
                );
                check_all_objects_on_page(compaction_page_handles.p(), to_be_aborted_page);
            }
            // Add another page that is filled with {num_objects} objects of size
            // {object_size}.
            let _scope3 = rt::scoped(handles::HandleScope::new(isolate));
            assert_true!(
                heap.old_space().try_expand(heap.main_thread_local_heap(), AllocationOrigin::Runtime),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)",
                520
            );
            let num_objects: i32 = 2;
            let used_memory = object_size.wrapping_mul(num_objects);
            rt::object!(VectorFixedArrayHandle, mut page_to_fill_handles => TestWithHeapInternals::create_padding(self, page_to_fill_handles.p(), used_memory, AllocationType::Old, object_size));
            assert_false!(
                page_to_fill_handles.empty(),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"page_to_fill_handles.empty()",
                525
            );
            let page_to_fill = NormalPage::from_heap_object((*page_to_fill_handles.front_mut()).deref().base);
            // We need to invoke GC without stack, otherwise no compaction is
            // performed.
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
            TestWithHeapInternals::set_force_oom(self, true);
            TestWithHeapInternals::invoke_major_gc(self);
            heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
            // The following check makes sure that we compacted "some" objects, while
            // leaving others in place.
            let mut in_place = true;
            let mut current = root_array;
            while current.get(0).ne(ReadOnlyRoots::from_heap(heap).undefined_value().base.base.base) {
                current =
                    Handle_2::with_object(cast::<FixedArray, Object, _, Tagged<FixedArray>>(current.get(0)), isolate);
                assert_true!(
                    is_fixed_array_heap_object(current.deref().base),
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    c"IsFixedArray(*current)",
                    546
                );
                if NormalPage::from_heap_object(current.deref().base) != to_be_aborted_page {
                    in_place = false;
                }
                let on_aborted_page = NormalPage::from_heap_object(current.deref().base) == to_be_aborted_page;
                let on_fill_page = NormalPage::from_heap_object(current.deref().base) == page_to_fill;
                expect_true_2!(
                    (in_place && on_aborted_page) || (!in_place && on_fill_page),
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    c"(in_place && on_aborted_page) || (!in_place && on_fill_page)",
                    555
                );
            }
            // Check that we at least migrated one object, as otherwise the test would
            // not trigger.
            expect_false!(in_place, c"../../test/unittests/heap/mark-compact-unittest.cc", c"in_place", 559);
            check_invariants_of_aborted_page(to_be_aborted_page);
        }
        heap.remove_near_heap_limit_callback(reset_oom.to_fn(), 0);
    }
}

pub static MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_INTRA_ABORTED_POINTERS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_compaction_partially_aborted_page_intra_aborted_pointers_test_test_info() {
    *MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_INTRA_ABORTED_POINTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkCompactTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompactionPartiallyAbortedPageIntraAbortedPointers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 465)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 465), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 465), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest>(TestFactoryImpl::<MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest>::new_mark_compact_test_compaction_partially_aborted_page_intra_aborted_pointers_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTestTestBodyClosure {
    pub _empty: u8,
}

impl MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(data: Ptr<rt::c_void>, limit: usize, p3: usize) -> usize {
        rt::zeroed!(Self).call(data, limit, p3)
    }

    pub unsafe fn __invoke_plain(p0: *mut rt::c_void, p1: usize, p2: usize) -> usize {
        Self::__invoke(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(&self, data: Ptr<rt::c_void>, limit: usize, p3: usize) -> usize {
        data.cast::<TestWithHeapInternals>().set_force_oom(false);
        limit
    }
}

impl MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_INTRA_ABORTED_POINTERS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTestVtable {
    pub destroy: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest),
    pub delete: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest),
    pub set_up: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest),
    pub tear_down: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest),
    pub test_body: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest),
    pub setup: unsafe fn(
        *mut MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_INTRA_ABORTED_POINTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTestVtable {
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
pub struct MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest, base: TestWithHeapInternalsAndContext);

impl MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.compact.to_value() || FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        // Test the scenario where we reach OOM during compaction and parts of the
        // page have already been migrated to a new one. Objects on the aborted page
        // are linked together and the very first object on the aborted page points
        // into new space. The test verifies that the remembered set entries are
        // properly cleared and rebuilt after aborting a page. Failing to do so can
        // result in other objects being allocated in the free space where their
        // payload looks like a valid new space pointer.

        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let objects_per_page: i32 = 10;
        let object_size = get_object_size(objects_per_page);
        let reset_oom =
            MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTestTestBodyClosure { _empty: 0 };
        heap.add_near_heap_limit_callback(reset_oom.to_fn(), self.p().cast());
        {
            let _scope1 = rt::scoped(handles::HandleScope::new(isolate));
            let root_array = isolate.factory().new_fixed_array(10, AllocationType::Old, AllocationHint::new());
            TestWithHeapInternals::seal_current_objects(self);
            let to_be_aborted_page: Ptr<NormalPage>;
            {
                let _temporary_scope = rt::scoped(handles::HandleScope::new(isolate));
                // Fill another page with objects of size {object_size} (last one is
                // properly adjusted).
                assert_true!(
                    heap.old_space().try_expand(heap.main_thread_local_heap(), AllocationOrigin::Runtime),
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)",
                    605
                );
                rt::object!(VectorFixedArrayHandle, mut compaction_page_handles => TestWithHeapInternals::create_padding(self, compaction_page_handles.p(), MemoryChunkLayout::allocatable_memory_in_data_page() as i32, AllocationType::Old, object_size));
                assert_false!(
                    compaction_page_handles.empty(),
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    c"compaction_page_handles.empty()",
                    609
                );
                // Sanity check that we have enough space for linking up arrays.
                {
                    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_u32_u32(c"compaction_page_handles.front()->length().value()".p(), c"2u".p(), Ptr::to(&mut compaction_page_handles.front_mut().length()).value_move(), Ptr::to(&mut 2)));
                    if !gtest_ar.to_bool() {
                        {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/heap/mark-compact-unittest.cc".p(),
                                    611,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                        return;
                    }
                }
                to_be_aborted_page = NormalPage::from_heap_object((*compaction_page_handles.front_mut()).deref().base);
                to_be_aborted_page.set_forced_evacuation_candidate_for_testing(true);
                let mut i = compaction_page_handles.size().wrapping_sub(1);
                while i > 0 {
                    compaction_page_handles.index_mut(i).set_value(
                        0,
                        TaggedObject::from_tagged_impl((*compaction_page_handles.index_mut(i - 1)).deref().base.base),
                        DEFAULT_MODE,
                    );
                    i -= 1;
                }
                root_array.set_value(
                    0,
                    TaggedObject::from_tagged_impl((*compaction_page_handles.back_mut()).deref().base.base),
                    DEFAULT_MODE,
                );
                let new_space_array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                    1,
                    AllocationType::Young,
                    AllocationHint::new(),
                ));
                expect_true!(
                    HeapLayout::in_young_generation_heap_object(new_space_array.deref().base),
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    c"HeapLayout::InYoungGeneration(*new_space_array)",
                    622
                );
                compaction_page_handles.front_mut().set_value(
                    1,
                    TaggedObject::from_tagged_impl(new_space_array.deref().base.base),
                    DEFAULT_MODE,
                );
                check_all_objects_on_page(compaction_page_handles.p(), to_be_aborted_page);
            }
            // Add another page that is filled with {num_objects} objects of size
            // {object_size}.
            let _scope3 = rt::scoped(handles::HandleScope::new(isolate));
            assert_true!(
                heap.old_space().try_expand(heap.main_thread_local_heap(), AllocationOrigin::Runtime),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)",
                632
            );
            let num_objects: i32 = 2;
            let used_memory = object_size.wrapping_mul(num_objects);
            rt::object!(VectorFixedArrayHandle, mut page_to_fill_handles => TestWithHeapInternals::create_padding(self, page_to_fill_handles.p(), used_memory, AllocationType::Old, object_size));
            assert_false!(
                page_to_fill_handles.empty(),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"page_to_fill_handles.empty()",
                637
            );
            let page_to_fill = NormalPage::from_heap_object((*page_to_fill_handles.front_mut()).deref().base);
            // We need to invoke GC without stack, otherwise no compaction is
            // performed.
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
            TestWithHeapInternals::set_force_oom(self, true);
            TestWithHeapInternals::invoke_major_gc(self);
            heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
            // The following check makes sure that we compacted "some" objects, while
            // leaving others in place.
            let mut in_place = true;
            let mut current = root_array;
            while current.get(0).ne(ReadOnlyRoots::from_heap(heap).undefined_value().base.base.base) {
                current =
                    Handle_2::with_object(cast::<FixedArray, Object, _, Tagged<FixedArray>>(current.get(0)), isolate);
                expect_false!(
                    HeapLayout::in_young_generation_heap_object(current.deref().base),
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    c"HeapLayout::InYoungGeneration(*current)",
                    658
                );
                assert_true!(
                    is_fixed_array_heap_object(current.deref().base),
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    c"IsFixedArray(*current)",
                    659
                );
                if NormalPage::from_heap_object(current.deref().base) != to_be_aborted_page {
                    in_place = false;
                }
                let on_aborted_page = NormalPage::from_heap_object(current.deref().base) == to_be_aborted_page;
                let on_fill_page = NormalPage::from_heap_object(current.deref().base) == page_to_fill;
                expect_true_2!(
                    (in_place && on_aborted_page) || (!in_place && on_fill_page),
                    c"../../test/unittests/heap/mark-compact-unittest.cc",
                    c"(in_place && on_aborted_page) || (!in_place && on_fill_page)",
                    668
                );
            }
            // Check that we at least migrated one object, as otherwise the test would
            // not trigger.
            expect_false!(in_place, c"../../test/unittests/heap/mark-compact-unittest.cc", c"in_place", 672);
            check_invariants_of_aborted_page(to_be_aborted_page);
            // Allocate a new object in new space.
            let holder = isolate.factory().new_fixed_array(10, AllocationType::Young, AllocationHint::new());
            // Create a broken address that looks like a tagged pointer to a new space
            // object.
            let mut broken_address = holder.address().wrapping_add((2 * TAGGED_SIZE) as usize).wrapping_add(1);
            // Convert it to a vector to create a string from it.
            let string_to_broken_address = Vector::<u8>::with_data(broken_address.p().cast(), TAGGED_SIZE as usize);
            let mut string = Handle_2::<String>::new();
            loop {
                // We know that the interesting slot will be on the aborted page and
                // hence we allocate until we get our string on the aborted page.
                // We used slot 1 in the fixed size array which corresponds to the
                // the first word in the string. Since the first object definitely
                // migrated we can just allocate until we hit the aborted page.
                string = isolate
                    .factory()
                    .new_string_from_one_byte(string_to_broken_address, AllocationType::Old)
                    .to_handle_checked();
                if NormalPage::from_heap_object(string.deref().base) == to_be_aborted_page {
                    break;
                }
            }
            // If remembered set entries are not properly filtered/reset for aborted
            // pages we have now a broken address at an object slot in old space and
            // the following scavenge will crash.
            TestWithHeapInternals::invoke_minor_gc(self);
        }
        heap.remove_near_heap_limit_callback(reset_oom.to_fn(), 0);
    }
}

pub static MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_WITH_REMEMBERED_SET_ENTRIES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_compaction_partially_aborted_page_with_remembered_set_entries_test_test_info() {
    *MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_WITH_REMEMBERED_SET_ENTRIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkCompactTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompactionPartiallyAbortedPageWithRememberedSetEntries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 567)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 567), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".p(), 567), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest>(TestFactoryImpl::<MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest>::new_mark_compact_test_compaction_partially_aborted_page_with_remembered_set_entries_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTestTestBodyClosure {
    pub _empty: u8,
}

impl MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(data: Ptr<rt::c_void>, limit: usize, p3: usize) -> usize {
        rt::zeroed!(Self).call(data, limit, p3)
    }

    pub unsafe fn __invoke_plain(p0: *mut rt::c_void, p1: usize, p2: usize) -> usize {
        Self::__invoke(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(&self, data: Ptr<rt::c_void>, limit: usize, p3: usize) -> usize {
        data.cast::<TestWithHeapInternals>().set_force_oom(false);
        limit
    }
}

impl MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_WITH_REMEMBERED_SET_ENTRIES_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTestVtable {
    pub destroy: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest),
    pub delete: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest),
    pub set_up: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest),
    pub tear_down: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest),
    pub test_body: unsafe fn(*mut MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest),
    pub setup: unsafe fn(
        *mut MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_WITH_REMEMBERED_SET_ENTRIES_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTestVtable {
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
