// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/mark-compact-unittest.cc

use crate::include::{v8_context, v8_isolate};
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_context::ExtensionConfiguration;
use crate::include::v8_isolate::{CreateParams, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, just};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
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
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::VectorFixedArrayHandle;
use crate::src::api::api::Utils;
use crate::src::base::flags::GCFlags;
use crate::src::base::strong_alias::{ClearFreedMemoryMode, SafeHeapObjectSize};
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, AllocationType, ConcurrencyMode, GarbageCollectionReason, GarbageCollector,
    MAX_REGULAR_HEAP_OBJECT_SIZE, NewJSObjectType, StoreOrigin, TAGGED_SIZE,
};
use crate::src::copies::include::v8_maybe::nothing_should_throw;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{
    CompleteSweepingReason, DisableConservativeStackScanningScopeForTesting, GCFlag, Heap,
    SweepingForcedFinalizationMode,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::live_object_range::{LiveObjectRange, LiveObjectRangeIterator};
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, is_fixed_array_heap_object, is_free_space_or_filler, is_js_function, is_js_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_u32_u32, cmp_helper_ge_usize_usize,
};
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
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, cmp_helper_ne_ptr_ptr,
    expect_true_4,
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
pub struct MarkCompactTestPromotionTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MarkCompactTestPromotionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        )));
        let heap = Isolate::heap_mut(isolate);
        TestWithHeapInternals::seal_current_objects(this as *mut TestWithHeapInternals);
        let array_length = fixed_array_len_from_size(MAX_REGULAR_HEAP_OBJECT_SIZE);
        let array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            array_length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // Array should be in the new space.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Heap::in_space(
                        heap,
                        array.deref().base,
                        AllocationSpace::NEW_SPACE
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
                        string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                        49,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->InSpace(*array, NEW_SPACE)".as_ptr(),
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
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        expect_true_4!(
            Heap::in_space(heap, array.deref().base, AllocationSpace::OLD_SPACE),
            c"../../test/unittests/heap/mark-compact-unittest.cc",
            c"heap->InSpace(*array, OLD_SPACE)"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Promotion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                35,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrMarkCompactTestPromotionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MarkCompactTestPromotionTest>,
                    UniquePtrMarkCompactTestPromotionTest,
                >(
                    TestFactoryImpl::<MarkCompactTestPromotionTest>::new_mark_compact_test_promotion_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactTestPromotionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(MARK_COMPACT_TEST_PROMOTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
        type_info: std::ptr::null(),
        slots: MarkCompactTestPromotionTestVtable {
            destroy: MarkCompactTestPromotionTest::destroy,
            delete: |p0| unsafe {
                MarkCompactTestPromotionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MarkCompactTestPromotionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestMarkCompactCollectorTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MarkCompactTestMarkCompactCollectorTest {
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
        rt::object!(
            no_incremental_marking = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).incremental_marking, false)
        );
        rt::object!(no_retain_maps = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).retain_maps_for_n_gc, 0));
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let heap = Isolate::heap_mut(isolate);
        let factory = Isolate::factory(isolate);
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        )));
        let global = DirectHandle::<JSGlobalObject>::with_object(
            Context::global_object(Isolate::context(isolate).arrow()),
            isolate,
        );
        // call mark-compact when heap is empty
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        let mut allocation = AllocationResult::new();
        if !FlagValues::SINGLE_GENERATION.to_bool() {
            // keep allocating garbage in new space until it fails
            let arraysize: u32 = 100;
            loop {
                allocation = TestWithHeapInternals::allocate_fixed_array_for_test(
                    this as *mut TestWithHeapInternals,
                    heap,
                    arraysize,
                    AllocationType::Young,
                );
                if allocation.is_failure() {
                    break;
                }
            }
            TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
            TestWithHeapInternals::allocate_fixed_array_for_test(
                this as *mut TestWithHeapInternals,
                heap,
                arraysize,
                AllocationType::Young,
            )
            .to_object_checked();
        }
        // keep allocating maps until it fails
        loop {
            allocation = TestWithHeapInternals::allocate_map_for_test(this as *mut TestWithHeapInternals, isolate);
            if allocation.is_failure() {
                break;
            }
        }
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::allocate_map_for_test(this as *mut TestWithHeapInternals, isolate).to_object_checked();
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            // allocate a garbage
            let func_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"theFunction"),
            ));
            let function =
                DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(factory, func_name));
            Object::set_property_isolate(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_global_object(global),
                DirectHandle::<Name>::from_direct_handle(func_name),
                DirectHandle::<Object>::from_direct_handle_js_function(function),
                StoreOrigin::MaybeKeyed,
                nothing_should_throw(),
            )
            .check();
            Factory::new_js_object(
                factory,
                function,
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
        }
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let func_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"theFunction"),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_4::<Maybe<bool>>(
                    &raw mut gtest_ar,
                    c"Just(true)".as_ptr(),
                    c"JSReceiver::HasOwnProperty(isolate, global, func_name)".as_ptr(),
                    &just::<bool>(true),
                    &JSReceiver::has_own_property_name(
                        isolate,
                        DirectHandle::<JSReceiver>::from_direct_handle_js_global_object(global),
                        DirectHandle::<Name>::from_direct_handle(func_name),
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
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            110,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let func_value = DirectHandle::<Object>::from_handle(
                Object::get_property_isolate(
                    isolate,
                    DirectHandle::<JSAny>::from_direct_handle_js_global_object(global),
                    DirectHandle::<Name>::from_direct_handle(func_name),
                )
                .to_handle_checked(),
            );
            assert_true!(
                a,
                is_js_function(func_value.deref_object()),
                c"../../test/unittests/heap/mark-compact-unittest.cc",
                c"IsJSFunction(*func_value)"
            );
            let function = cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(func_value);
            let obj = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
                factory,
                function,
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            let obj_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"theObject"),
            ));
            Object::set_property_isolate(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_global_object(global),
                DirectHandle::<Name>::from_direct_handle(obj_name),
                DirectHandle::<Object>::from_direct_handle_js_object(obj),
                StoreOrigin::MaybeKeyed,
                nothing_should_throw(),
            )
            .check();
            let prop_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"theSlot"),
            ));
            let twenty_three = DirectHandle::<Smi>::with_object_smi(Smi::from_int(23), isolate);
            Object::set_property_isolate(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_object(obj),
                DirectHandle::<Name>::from_direct_handle(prop_name),
                DirectHandle::<Object>::from_direct_handle_smi(twenty_three),
                StoreOrigin::MaybeKeyed,
                nothing_should_throw(),
            )
            .check();
        }
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let obj_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"theObject"),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_4::<Maybe<bool>>(
                    &raw mut gtest_ar,
                    c"Just(true)".as_ptr(),
                    c"JSReceiver::HasOwnProperty(isolate, global, obj_name)".as_ptr(),
                    &just::<bool>(true),
                    &JSReceiver::has_own_property_name(
                        isolate,
                        DirectHandle::<JSReceiver>::from_direct_handle_js_global_object(global),
                        DirectHandle::<Name>::from_direct_handle(obj_name),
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
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            130,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let object = DirectHandle::<Object>::from_handle(
                Object::get_property_isolate(
                    isolate,
                    DirectHandle::<JSAny>::from_direct_handle_js_global_object(global),
                    DirectHandle::<Name>::from_direct_handle(obj_name),
                )
                .to_handle_checked(),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(is_js_object(object.deref_object())),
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
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                            133,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsJSObject(*object)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            let prop_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                string_view::of(c"theSlot"),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TaggedObject, TaggedSmi>(
                    &raw mut gtest_ar,
                    c"*Object::GetProperty(isolate, Cast<JSObject>(object), prop_name) .ToHandleChecked()".as_ptr(),
                    c"Smi::FromInt(23)".as_ptr(),
                    &Object::get_property_isolate(
                        isolate,
                        DirectHandle::<JSAny>::from_direct_handle_js_object(cast::<
                            DirectHandle<Object>,
                            DirectHandle<JSObject>,
                            JSObject,
                            Object,
                        >(object)),
                        DirectHandle::<Name>::from_direct_handle(prop_name),
                    )
                    .to_handle_checked()
                    .deref_object(),
                    &Smi::from_int(23),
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
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            137,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static MARK_COMPACT_TEST_MARK_COMPACT_COLLECTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_mark_compact_collector_test_test_info() {
    *MARK_COMPACT_TEST_MARK_COMPACT_COLLECTOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MarkCompactCollector".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 55)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 55), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 55), UniquePtrMarkCompactTestMarkCompactCollectorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkCompactTestMarkCompactCollectorTest>, UniquePtrMarkCompactTestMarkCompactCollectorTest>(TestFactoryImpl::<MarkCompactTestMarkCompactCollectorTest>::new_mark_compact_test_mark_compact_collector_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkCompactTestMarkCompactCollectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(MARK_COMPACT_TEST_MARK_COMPACT_COLLECTOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: MarkCompactTestMarkCompactCollectorTestVtable {
        destroy: MarkCompactTestMarkCompactCollectorTest::destroy,
        delete: |p0| unsafe {
            MarkCompactTestMarkCompactCollectorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkCompactTestMarkCompactCollectorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestDoNotEvacuatePinnedPagesTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MarkCompactTestDoNotEvacuatePinnedPagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.compact.to_bool()
            || !FlagValues::SINGLE_GENERATION.to_bool()
            || V8_FLAGS.precise_object_pinning.to_bool()
        {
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
        rt::object!(
            compact_on_every_full_gc =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).compact_on_every_full_gc, true)
        );
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let heap = Isolate::heap_mut(isolate);
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
        TestWithHeapInternals::seal_current_objects(this as *mut TestWithHeapInternals);
        let mut handles = rt::room!(VectorFixedArrayHandle);
        TestWithHeapInternals::create_padding(
            &raw mut handles,
            this as *mut TestWithHeapInternals,
            MemoryChunkLayout::allocatable_memory_in_data_page() as i32,
            AllocationType::Old,
            MAX_REGULAR_HEAP_OBJECT_SIZE,
        );
        let _handles = rt::guard(&raw mut handles);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(VectorFixedArrayHandle::empty(&raw const handles)),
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                        161,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"handles.empty()".as_ptr(),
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
        let chunk =
            MemoryChunk::from_heap_object::<FixedArray>((*VectorFixedArrayHandle::front_mut(&raw mut handles)).deref());
        let page =
            MutablePage::from_heap_object(isolate, (*VectorFixedArrayHandle::front_mut(&raw mut handles)).deref().base);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Heap::in_space(
                        heap,
                        (*VectorFixedArrayHandle::front_mut(&raw mut handles)).deref().base,
                        AllocationSpace::OLD_SPACE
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
                        string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                        166,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->InSpace(*handles.front(), OLD_SPACE)".as_ptr(),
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
        BasePage::set_is_pinned_for_testing(page as *mut BasePage, true);
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        Heap::ensure_sweeping_completed(heap, SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
        // The pinned flag should prevent the page from moving.
        let mut begin = VectorFixedArrayHandle::begin_mut(&raw mut handles);
        let end = VectorFixedArrayHandle::end_mut(&raw mut handles);
        while !eq_wrap_iter::<Handle<FixedArray>>(begin, end) {
            let object = DirectHandle::<FixedArray>::from_handle(*begin.deref());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut MemoryChunk, *mut MemoryChunk>(
                    &raw mut gtest_ar,
                    c"chunk".as_ptr(),
                    c"MemoryChunk::FromHeapObject(*object)".as_ptr(),
                    &raw const chunk,
                    &MemoryChunk::from_heap_object::<FixedArray>(object.deref()),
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
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            175,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            __wrap_iter::<*mut Handle<FixedArray>>::inc(&raw mut begin);
        }
        BasePage::set_is_pinned_for_testing(page as *mut BasePage, false);
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        Heap::ensure_sweeping_completed(heap, SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
        // `compact_on_every_full_gc` ensures that this page is an evacuation
        // candidate, so with the pin flag cleared compaction should now move it.
        let mut begin_2 = VectorFixedArrayHandle::begin_mut(&raw mut handles);
        let end_2 = VectorFixedArrayHandle::end_mut(&raw mut handles);
        while !eq_wrap_iter::<Handle<FixedArray>>(begin_2, end_2) {
            let object = DirectHandle::<FixedArray>::from_handle(*begin_2.deref());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_ptr_ptr::<MemoryChunk>(
                    &raw mut gtest_ar,
                    c"chunk".as_ptr(),
                    c"MemoryChunk::FromHeapObject(*object)".as_ptr(),
                    &raw const chunk,
                    &MemoryChunk::from_heap_object::<FixedArray>(object.deref()),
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
                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                            187,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            __wrap_iter::<*mut Handle<FixedArray>>::inc(&raw mut begin_2);
        }
    }
}

pub static MARK_COMPACT_TEST_DO_NOT_EVACUATE_PINNED_PAGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_do_not_evacuate_pinned_pages_test_test_info() {
    *MARK_COMPACT_TEST_DO_NOT_EVACUATE_PINNED_PAGES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DoNotEvacuatePinnedPages".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 141)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 141), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 141), UniquePtrMarkCompactTestDoNotEvacuatePinnedPagesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkCompactTestDoNotEvacuatePinnedPagesTest>, UniquePtrMarkCompactTestDoNotEvacuatePinnedPagesTest>(TestFactoryImpl::<MarkCompactTestDoNotEvacuatePinnedPagesTest>::new_mark_compact_test_do_not_evacuate_pinned_pages_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkCompactTestDoNotEvacuatePinnedPagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(MARK_COMPACT_TEST_DO_NOT_EVACUATE_PINNED_PAGES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: MarkCompactTestDoNotEvacuatePinnedPagesTestVtable {
        destroy: MarkCompactTestDoNotEvacuatePinnedPagesTest::destroy,
        delete: |p0| unsafe {
            MarkCompactTestDoNotEvacuatePinnedPagesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkCompactTestDoNotEvacuatePinnedPagesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestRegress5829Test {
    pub base: TestWithHeapInternalsAndContext,
}

impl MarkCompactTestRegress5829Test {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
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
        let _sc = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let heap = Isolate::heap_mut(isolate);
        TestWithHeapInternals::seal_current_objects(this as *mut TestWithHeapInternals);
        let marking = Heap::incremental_marking(heap);
        if Heap::sweeping_in_progress(heap) {
            Heap::ensure_sweeping_completed(
                heap,
                SweepingForcedFinalizationMode::V8Only,
                CompleteSweepingReason::Testing,
            );
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        IncrementalMarking::is_marking(marking) || IncrementalMarking::is_stopped(marking)
                    ),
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
                        string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                        203,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking->IsMarking() || marking->IsStopped()".as_ptr(),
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
        if IncrementalMarking::is_stopped(marking) {
            Heap::start_incremental_marking(
                heap,
                GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
                GarbageCollector::MARK_COMPACTOR,
                c"missing reason".as_ptr(),
            );
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(IncrementalMarking::is_marking(marking)),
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                        208,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking->IsMarking()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(IncrementalMarking::black_allocation(marking)),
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
                        string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                        209,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking->black_allocation()".as_ptr(),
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
        let array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            10,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let old_end = HeapObject::address(array.arrow().arrow().arrow() as *const HeapObject)
            .wrapping_add(HeapObject::size(array.arrow().arrow().arrow() as *const HeapObject) as usize);
        // Right trim the array without clearing the mark bits.
        FixedArrayBase::set_length(array.arrow().arrow().arrow() as *mut FixedArrayBase, 9);
        Heap::create_filler_object_at(
            heap,
            old_end.wrapping_sub(TAGGED_SIZE as usize),
            TAGGED_SIZE,
            ClearFreedMemoryMode::new(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        Heap::free_main_thread_linear_allocation_areas(heap);
        let page = NormalPage::from_address(HeapObject::address(array.arrow().arrow().arrow() as *const HeapObject));
        let mut range = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::new(page);
        let mut begin = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::begin(&raw mut range);
        let end = LiveObjectRange::<{ ConcurrencyMode::Synchronous as u8 }>::end(&raw mut range);
        while LiveObjectRangeIterator::<{ ConcurrencyMode::Synchronous as u8 }>::ne(&raw const begin, end) {
            let object_and_size =
                LiveObjectRangeIterator::<{ ConcurrencyMode::Synchronous as u8 }>::deref(&raw mut begin);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(is_free_space_or_filler(object_and_size.first)),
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
                            string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                            220,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsFreeSpaceOrFiller(object_and_size.first)".as_ptr(),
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
            LiveObjectRangeIterator::<{ ConcurrencyMode::Synchronous as u8 }>::inc(&raw mut begin);
        }
    }
}

pub static MARK_COMPACT_TEST_REGRESS5829_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_regress5829_test_test_info() {
    *MARK_COMPACT_TEST_REGRESS5829_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Regress5829".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                191,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                191,
            ),
            UniquePtrMarkCompactTestRegress5829Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MarkCompactTestRegress5829Test>,
                    UniquePtrMarkCompactTestRegress5829Test,
                >(
                    TestFactoryImpl::<MarkCompactTestRegress5829Test>::new_mark_compact_test_regress5829_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactTestRegress5829Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(MARK_COMPACT_TEST_REGRESS5829_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
        type_info: std::ptr::null(),
        slots: MarkCompactTestRegress5829TestVtable {
            destroy: MarkCompactTestRegress5829Test::destroy,
            delete: |p0| unsafe {
                MarkCompactTestRegress5829Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MarkCompactTestRegress5829Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestIncrementalMarkingUsingTasksTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MarkCompactTestIncrementalMarkingUsingTasksTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            scope_stress_concurrent_allocation =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false)
        );
        rt::object!(
            scope_stress_incremental_marking =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).stress_incremental_marking, false)
        );
        let marking = Heap::incremental_marking(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        if IncrementalMarking::is_marking(marking) {
            TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
        }
        TestWithHeapInternals::simulate_full_space(Heap::old_space(TestWithHeapInternals::heap(
            this as *const TestWithHeapInternals,
        )) as *mut PagedSpace);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(IncrementalMarking::is_stopped(marking)),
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
                        string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                        234,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking->IsStopped()".as_ptr(),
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
        Heap::start_incremental_marking(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(IncrementalMarking::is_major_marking(marking)),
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
                        string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                        238,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking->IsMajorMarking()".as_ptr(),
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
        while IncrementalMarking::is_major_marking(marking) {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result:
                            AssertionResult::from_bool(
                                pump_message_loop(
                                    V8::get_current_platform(),
                                    WithIsolateMixin::<
                                        WithCppHeap<TestWithPlatform>,
                                        { CountersMode::NoCounters as u32 },
                                    >::v8_isolate(
                                        this as *const WithIsolateMixin<
                                            WithCppHeap<TestWithPlatform>,
                                            { CountersMode::NoCounters as u32 },
                                        >
                                    ),
                                    MessageLoopBehavior::DoNotWait
                                )
                            ),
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
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                            241,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8::platform::PumpMessageLoop(V8::GetCurrentPlatform(), v8_isolate())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(IncrementalMarking::is_stopped(marking)),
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
                        string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                        243,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking->IsStopped()".as_ptr(),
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

pub static MARK_COMPACT_TEST_INCREMENTAL_MARKING_USING_TASKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_incremental_marking_using_tasks_test_test_info() {
    *MARK_COMPACT_TEST_INCREMENTAL_MARKING_USING_TASKS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IncrementalMarkingUsingTasks".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 224)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 224), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 224), UniquePtrMarkCompactTestIncrementalMarkingUsingTasksTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkCompactTestIncrementalMarkingUsingTasksTest>, UniquePtrMarkCompactTestIncrementalMarkingUsingTasksTest>(TestFactoryImpl::<MarkCompactTestIncrementalMarkingUsingTasksTest>::new_mark_compact_test_incremental_marking_using_tasks_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkCompactTestIncrementalMarkingUsingTasksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(MARK_COMPACT_TEST_INCREMENTAL_MARKING_USING_TASKS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: MarkCompactTestIncrementalMarkingUsingTasksTestVtable {
        destroy: MarkCompactTestIncrementalMarkingUsingTasksTest::destroy,
        delete: |p0| unsafe {
            MarkCompactTestIncrementalMarkingUsingTasksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkCompactTestIncrementalMarkingUsingTasksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestConcurrentMarkingMarkedBytesTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MarkCompactTestConcurrentMarkingMarkedBytesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() || !V8_FLAGS.concurrent_marking.to_bool() {
            return;
        }
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let heap = Isolate::heap_mut(isolate);
        let _sc = rt::scoped(handles::HandleScope::new(isolate));
        let root = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            1000000,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        if !IncrementalMarking::is_stopped(Heap::incremental_marking(heap)) {
            return;
        }
        // Store array in Global such that it is part of the root set when
        // starting incremental marking.
        let _global_root = rt::scoped(Global::<Value>::with_isolate(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Utils::to_local_object(cast::<DirectHandle<FixedArray>, DirectHandle<Object>, Object, FixedArray>(root)),
        ));
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, false);
        // Ensure that objects are published to the global marking worklist such that
        // the concurrent markers can pick it up.
        MarkingWorklistsLocal::publish(MarkCompactCollector::local_marking_worklists(Heap::mark_compact_collector(
            heap,
        )));
        ConcurrentMarking::join_job_for_testing(Heap::concurrent_marking(heap));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_usize(
                &raw mut gtest_ar,
                c"heap->concurrent_marking()->TotalMarkedBytes()".as_ptr(),
                c"static_cast<size_t>(root->Size())".as_ptr(),
                &ConcurrentMarking::total_marked_bytes(Heap::concurrent_marking(heap)),
                &(HeapObject::size(root.arrow().arrow().arrow() as *const HeapObject) as usize),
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
                        c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                        266,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MARK_COMPACT_TEST_CONCURRENT_MARKING_MARKED_BYTES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_concurrent_marking_marked_bytes_test_test_info() {
    *MARK_COMPACT_TEST_CONCURRENT_MARKING_MARKED_BYTES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ConcurrentMarkingMarkedBytes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 246)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 246), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 246), UniquePtrMarkCompactTestConcurrentMarkingMarkedBytesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkCompactTestConcurrentMarkingMarkedBytesTest>, UniquePtrMarkCompactTestConcurrentMarkingMarkedBytesTest>(TestFactoryImpl::<MarkCompactTestConcurrentMarkingMarkedBytesTest>::new_mark_compact_test_concurrent_marking_marked_bytes_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkCompactTestConcurrentMarkingMarkedBytesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(MARK_COMPACT_TEST_CONCURRENT_MARKING_MARKED_BYTES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: MarkCompactTestConcurrentMarkingMarkedBytesTestVtable {
        destroy: MarkCompactTestConcurrentMarkingMarkedBytesTest::destroy,
        delete: |p0| unsafe {
            MarkCompactTestConcurrentMarkingMarkedBytesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkCompactTestConcurrentMarkingMarkedBytesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest {
    pub base: TestWithPlatformAndHeapInternals,
}

impl MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() || !V8_FLAGS.concurrent_marking.to_bool() {
            return;
        }
        // Create and dispose a standalone Isolate directly because IsolateWrapper
        // pumps the message loop before Dispose(), which would finish marking early.
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_p(ArrayBufferAllocator::new_default_allocator()));
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = allocator.get();
        let isolate = v8_isolate::Isolate::make(create_params);
        {
            let i_isolate = isolate as *mut Isolate;
            let factory = Isolate::factory(i_isolate);
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            v8_context::Context::enter(Local::<v8_context::Context>::arrow(&v8_context::Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            )));
            for _ in 0..10000i32 {
                Factory::new_js_weak_map(factory);
            }
            let heap = Isolate::heap_mut(i_isolate);
            HeapInternalsBase::simulate_incremental_marking(this as *mut HeapInternalsBase, heap, false);
        }
        v8_isolate::Isolate::dispose(isolate);
    }
}

pub static MARK_COMPACT_PLATFORM_TEST_CONCURRENT_MARKING_STOPPED_ON_TEARDOWN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_mark_compact_platform_test_concurrent_marking_stopped_on_teardown_test_test_info() {
    *MARK_COMPACT_PLATFORM_TEST_CONCURRENT_MARKING_STOPPED_ON_TEARDOWN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MarkCompactPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ConcurrentMarkingStoppedOnTeardown".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                269,
            ))
            .0,
            get_type_id_test_with_platform_and_heap_internals(),
            SuiteApiResolver::<TestWithPlatformAndHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                269,
            ),
            SuiteApiResolver::<TestWithPlatformAndHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                269,
            ),
            UniquePtrMarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest>,
                        UniquePtrMarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest,
                    >(TestFactoryImpl::<
                        MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest,
                    >::new_mark_compact_platform_test_concurrent_marking_stopped_on_teardown_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatformAndHeapInternals::construct(this as *mut TestWithPlatformAndHeapInternals);
        *(this as *mut *const rt::Table) =
            rt::table!(MARK_COMPACT_PLATFORM_TEST_CONCURRENT_MARKING_STOPPED_ON_TEARDOWN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithPlatformAndHeapInternals::destroy(this as *mut TestWithPlatformAndHeapInternals);
    }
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
    type_info: std::ptr::null(),
    slots: MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTestVtable {
        destroy: MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest::destroy,
        delete: |p0| unsafe {
            MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkCompactPlatformTestConcurrentMarkingStoppedOnTeardownTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn check_invariants_of_aborted_page(page: *mut NormalPage) {
    // Check invariants:
    // 1) Markbits are cleared
    // 2) The page is not marked as evacuation candidate anymore
    // 3) The page is not marked as aborted compaction anymore.
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(MarkingBitmap::is_clean(MutablePage::marking_bitmap_mut(
                    page as *mut MutablePage
                ))),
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
                    string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                    306,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"page->marking_bitmap()->IsClean()".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(BasePage::is_evacuation_candidate(
                    page as *const BasePage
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
                    string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                    307,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"page->is_evacuation_candidate()".as_ptr(),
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
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(BasePage::evacuation_was_aborted(page as *const BasePage)),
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
                    string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                    308,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"page->evacuation_was_aborted()".as_ptr(),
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
}

pub unsafe fn check_all_objects_on_page(handles: *const VectorFixedArrayHandle, page: *mut NormalPage) {
    let mut begin = VectorFixedArrayHandle::begin(handles);
    let end = VectorFixedArrayHandle::end(handles);
    while !eq_wrap_iter_wrap_iter::<Handle<FixedArray>>(begin, end) {
        let fixed_array = DirectHandle::<FixedArray>::from_handle(*begin.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut NormalPage, *mut NormalPage>(
                &raw mut gtest_ar,
                c"NormalPage::FromHeapObject(*fixed_array)".as_ptr(),
                c"page".as_ptr(),
                &NormalPage::from_heap_object(fixed_array.deref().base),
                &raw const page,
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
                        c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                        314,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        __wrap_iter::<*const Handle<FixedArray>>::inc(&raw mut begin);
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

impl MarkCompactTestCompactionFullAbortedPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.compact.to_bool() {
            return;
        }
        // Test the scenario where we reach OOM during compaction and the whole page
        // is aborted.

        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let heap = Isolate::heap_mut(isolate);
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let reset_oom = MarkCompactTestCompactionFullAbortedPageTestTestBodyClosure { _empty: 0 };
        Heap::add_near_heap_limit_callback(
            heap,
            MarkCompactTestCompactionFullAbortedPageTestTestBodyClosure::to_fn(&raw const reset_oom),
            this as *mut rt::c_void,
        );
        {
            let _scope1 = rt::scoped(handles::HandleScope::new(isolate));
            TestWithHeapInternals::seal_current_objects(this as *mut TestWithHeapInternals);
            {
                let _scope2 = rt::scoped(handles::HandleScope::new(isolate));
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(PagedSpaceBase::try_expand(
                                Heap::old_space(heap) as *mut PagedSpaceBase,
                                Heap::main_thread_local_heap(heap),
                                AllocationOrigin::Runtime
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
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                354,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                        return;
                    }
                }
                let mut compaction_page_handles = rt::room!(VectorFixedArrayHandle);
                TestWithHeapInternals::create_padding(
                    &raw mut compaction_page_handles,
                    this as *mut TestWithHeapInternals,
                    MemoryChunkLayout::allocatable_memory_in_data_page() as i32,
                    AllocationType::Old,
                    MAX_REGULAR_HEAP_OBJECT_SIZE,
                );
                let _compaction_page_handles = rt::guard(&raw mut compaction_page_handles);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(VectorFixedArrayHandle::empty(
                                &raw const compaction_page_handles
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
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                358,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"compaction_page_handles.empty()".as_ptr(),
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
                let to_be_aborted_page = NormalPage::from_heap_object(
                    (*VectorFixedArrayHandle::front_mut(&raw mut compaction_page_handles)).deref().base,
                );
                BasePage::set_forced_evacuation_candidate_for_testing(to_be_aborted_page as *mut BasePage, true);
                check_all_objects_on_page(&raw const compaction_page_handles, to_be_aborted_page);
                TestWithHeapInternals::set_force_oom(this as *mut TestWithHeapInternals, true);
                TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
                Heap::ensure_sweeping_completed(
                    heap,
                    SweepingForcedFinalizationMode::V8Only,
                    CompleteSweepingReason::Testing,
                );
                // Check that all handles still point to the same page, i.e., compaction
                // has been aborted on the page.
                let mut begin = VectorFixedArrayHandle::begin_mut(&raw mut compaction_page_handles);
                let end = VectorFixedArrayHandle::end_mut(&raw mut compaction_page_handles);
                while !eq_wrap_iter::<Handle<FixedArray>>(begin, end) {
                    let object = DirectHandle::<FixedArray>::from_handle(*begin.deref());
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<*mut NormalPage, *mut NormalPage>(
                            &raw mut gtest_ar,
                            c"to_be_aborted_page".as_ptr(),
                            c"NormalPage::FromHeapObject(*object)".as_ptr(),
                            &raw const to_be_aborted_page,
                            &NormalPage::from_heap_object(object.deref().base),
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
                                    c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                    373,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    __wrap_iter::<*mut Handle<FixedArray>>::inc(&raw mut begin);
                }
                check_invariants_of_aborted_page(to_be_aborted_page);
            }
        }
        Heap::remove_near_heap_limit_callback(
            heap,
            MarkCompactTestCompactionFullAbortedPageTestTestBodyClosure::to_fn(&raw const reset_oom),
            0,
        );
    }
}

pub static MARK_COMPACT_TEST_COMPACTION_FULL_ABORTED_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_compaction_full_aborted_page_test_test_info() {
    *MARK_COMPACT_TEST_COMPACTION_FULL_ABORTED_PAGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CompactionFullAbortedPage".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 329)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 329), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 329), UniquePtrMarkCompactTestCompactionFullAbortedPageTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkCompactTestCompactionFullAbortedPageTest>, UniquePtrMarkCompactTestCompactionFullAbortedPageTest>(TestFactoryImpl::<MarkCompactTestCompactionFullAbortedPageTest>::new_mark_compact_test_compaction_full_aborted_page_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionFullAbortedPageTestTestBodyClosure {
    pub _empty: u8,
}

impl MarkCompactTestCompactionFullAbortedPageTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        Self::call(std::ptr::null::<Self>(), data, limit, p3)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        TestWithHeapInternals::set_force_oom(data as *mut TestWithHeapInternals, false);
        limit
    }
}

impl MarkCompactTestCompactionFullAbortedPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(MARK_COMPACT_TEST_COMPACTION_FULL_ABORTED_PAGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: MarkCompactTestCompactionFullAbortedPageTestVtable {
        destroy: MarkCompactTestCompactionFullAbortedPageTest::destroy,
        delete: |p0| unsafe {
            MarkCompactTestCompactionFullAbortedPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkCompactTestCompactionFullAbortedPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionPartiallyAbortedPageTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MarkCompactTestCompactionPartiallyAbortedPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.compact.to_bool() {
            return;
        }
        // Test the scenario where we reach OOM during compaction and parts of the
        // page have already been migrated to a new one.

        // Disable concurrent sweeping to ensure memory is in an expected state, i.e.,
        // we can reach the state of a half aborted page.
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let heap = Isolate::heap_mut(isolate);
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let objects_per_page: i32 = 10;
        let object_size = get_object_size(objects_per_page);
        let reset_oom = MarkCompactTestCompactionPartiallyAbortedPageTestTestBodyClosure { _empty: 0 };
        Heap::add_near_heap_limit_callback(
            heap,
            MarkCompactTestCompactionPartiallyAbortedPageTestTestBodyClosure::to_fn(&raw const reset_oom),
            this as *mut rt::c_void,
        );
        {
            let _scope1 = rt::scoped(handles::HandleScope::new(isolate));
            TestWithHeapInternals::seal_current_objects(this as *mut TestWithHeapInternals);
            {
                let _scope2 = rt::scoped(handles::HandleScope::new(isolate));
                // Fill another page with objects of size {object_size} (last one is
                // properly adjusted).
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(PagedSpaceBase::try_expand(
                                Heap::old_space(heap) as *mut PagedSpaceBase,
                                Heap::main_thread_local_heap(heap),
                                AllocationOrigin::Runtime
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
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                412,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                        return;
                    }
                }
                let mut compaction_page_handles = rt::room!(VectorFixedArrayHandle);
                TestWithHeapInternals::create_padding(
                    &raw mut compaction_page_handles,
                    this as *mut TestWithHeapInternals,
                    MemoryChunkLayout::allocatable_memory_in_data_page() as i32,
                    AllocationType::Old,
                    object_size,
                );
                let _compaction_page_handles = rt::guard(&raw mut compaction_page_handles);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(VectorFixedArrayHandle::empty(
                                &raw const compaction_page_handles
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
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                416,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"compaction_page_handles.empty()".as_ptr(),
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
                let to_be_aborted_page = NormalPage::from_heap_object(
                    (*VectorFixedArrayHandle::front_mut(&raw mut compaction_page_handles)).deref().base,
                );
                BasePage::set_forced_evacuation_candidate_for_testing(to_be_aborted_page as *mut BasePage, true);
                check_all_objects_on_page(&raw const compaction_page_handles, to_be_aborted_page);
                {
                    // Add another page that is filled with {num_objects} objects of size
                    // {object_size}.
                    let _scope3 = rt::scoped(handles::HandleScope::new(isolate));
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(PagedSpaceBase::try_expand(
                                    Heap::old_space(heap) as *mut PagedSpaceBase,
                                    Heap::main_thread_local_heap(heap),
                                    AllocationOrigin::Runtime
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
                                    TestPartResultType::FatalFailure,
                                    string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                    427,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    let num_objects: i32 = 3;
                    let mut page_to_fill_handles = rt::room!(VectorFixedArrayHandle);
                    TestWithHeapInternals::create_padding(
                        &raw mut page_to_fill_handles,
                        this as *mut TestWithHeapInternals,
                        object_size.wrapping_mul(num_objects),
                        AllocationType::Old,
                        object_size,
                    );
                    let _page_to_fill_handles = rt::guard(&raw mut page_to_fill_handles);
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(VectorFixedArrayHandle::empty(
                                    &raw const page_to_fill_handles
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
                                    TestPartResultType::FatalFailure,
                                    string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                    431,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"page_to_fill_handles.empty()".as_ptr(),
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
                    let page_to_fill = NormalPage::from_address(HeapObject::address(
                        (*VectorFixedArrayHandle::front_mut(&raw mut page_to_fill_handles)).arrow().arrow()
                            as *const HeapObject,
                    ));
                    TestWithHeapInternals::set_force_oom(this as *mut TestWithHeapInternals, true);
                    TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
                    Heap::ensure_sweeping_completed(
                        heap,
                        SweepingForcedFinalizationMode::V8Only,
                        CompleteSweepingReason::Testing,
                    );
                    let mut migration_aborted = false;
                    let mut begin = VectorFixedArrayHandle::begin_mut(&raw mut compaction_page_handles);
                    let end = VectorFixedArrayHandle::end_mut(&raw mut compaction_page_handles);
                    while !eq_wrap_iter::<Handle<FixedArray>>(begin, end) {
                        let object = DirectHandle::<FixedArray>::from_handle(*begin.deref());
                        // Once compaction has been aborted, all following objects still have
                        // to be on the initial page.
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(
                                        !migration_aborted
                                            || NormalPage::from_heap_object(object.deref().base) == to_be_aborted_page
                                    ),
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
                                        string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                        447,
                                        string::to_string_view({
                                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"!migration_aborted || (NormalPage::FromHeapObject(*object) == to_be_aborted_page)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                            t_2.live()
                                        }),
                                    );
                                    AssertHelper::assign(t_3.live(), a);
                                }
                            }
                        }
                        if NormalPage::from_heap_object(object.deref().base) == to_be_aborted_page {
                            // This object has not been migrated.
                            migration_aborted = true;
                        } else {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<*mut NormalPage, *mut NormalPage>(
                                    &raw mut gtest_ar,
                                    c"NormalPage::FromHeapObject(*object)".as_ptr(),
                                    c"page_to_fill".as_ptr(),
                                    &NormalPage::from_heap_object(object.deref().base),
                                    &raw const page_to_fill,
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
                                            c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                            452,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                        }
                        __wrap_iter::<*mut Handle<FixedArray>>::inc(&raw mut begin);
                    }
                    // Check that we actually created a scenario with a partially aborted
                    // page.
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(migration_aborted),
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
                                    string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                    457,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"migration_aborted".as_ptr(),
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
                    check_invariants_of_aborted_page(to_be_aborted_page);
                }
            }
        }
        Heap::remove_near_heap_limit_callback(
            heap,
            MarkCompactTestCompactionPartiallyAbortedPageTestTestBodyClosure::to_fn(&raw const reset_oom),
            0,
        );
    }
}

pub static MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_compaction_partially_aborted_page_test_test_info() {
    *MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CompactionPartiallyAbortedPage".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 381)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 381), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 381), UniquePtrMarkCompactTestCompactionPartiallyAbortedPageTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkCompactTestCompactionPartiallyAbortedPageTest>, UniquePtrMarkCompactTestCompactionPartiallyAbortedPageTest>(TestFactoryImpl::<MarkCompactTestCompactionPartiallyAbortedPageTest>::new_mark_compact_test_compaction_partially_aborted_page_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionPartiallyAbortedPageTestTestBodyClosure {
    pub _empty: u8,
}

impl MarkCompactTestCompactionPartiallyAbortedPageTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        Self::call(std::ptr::null::<Self>(), data, limit, p3)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        TestWithHeapInternals::set_force_oom(data as *mut TestWithHeapInternals, false);
        limit
    }
}

impl MarkCompactTestCompactionPartiallyAbortedPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: MarkCompactTestCompactionPartiallyAbortedPageTestVtable {
        destroy: MarkCompactTestCompactionPartiallyAbortedPageTest::destroy,
        delete: |p0| unsafe {
            MarkCompactTestCompactionPartiallyAbortedPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkCompactTestCompactionPartiallyAbortedPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.compact.to_bool() {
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
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let heap = Isolate::heap_mut(isolate);
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let objects_per_page: i32 = 10;
        let object_size = get_object_size(objects_per_page);
        let reset_oom =
            MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTestTestBodyClosure { _empty: 0 };
        Heap::add_near_heap_limit_callback(
            heap,
            MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTestTestBodyClosure::to_fn(
                &raw const reset_oom,
            ),
            this as *mut rt::c_void,
        );
        {
            let _scope1 = rt::scoped(handles::HandleScope::new(isolate));
            let root_array = FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                10,
                AllocationType::Old,
                AllocationHint::new(),
            );
            TestWithHeapInternals::seal_current_objects(this as *mut TestWithHeapInternals);
            let to_be_aborted_page: *mut NormalPage;
            {
                let _temporary_scope = rt::scoped(handles::HandleScope::new(isolate));
                // Fill a fresh page with objects of size {object_size} (last one is
                // properly adjusted).
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(PagedSpaceBase::try_expand(
                                Heap::old_space(heap) as *mut PagedSpaceBase,
                                Heap::main_thread_local_heap(heap),
                                AllocationOrigin::Runtime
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
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                501,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                        return;
                    }
                }
                let mut compaction_page_handles = rt::room!(VectorFixedArrayHandle);
                TestWithHeapInternals::create_padding(
                    &raw mut compaction_page_handles,
                    this as *mut TestWithHeapInternals,
                    MemoryChunkLayout::allocatable_memory_in_data_page() as i32,
                    AllocationType::Old,
                    object_size,
                );
                let _compaction_page_handles = rt::guard(&raw mut compaction_page_handles);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(VectorFixedArrayHandle::empty(
                                &raw const compaction_page_handles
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
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                505,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"compaction_page_handles.empty()".as_ptr(),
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
                to_be_aborted_page = NormalPage::from_heap_object(
                    (*VectorFixedArrayHandle::front_mut(&raw mut compaction_page_handles)).deref().base,
                );
                BasePage::set_forced_evacuation_candidate_for_testing(to_be_aborted_page as *mut BasePage, true);
                let mut i = VectorFixedArrayHandle::size(&raw const compaction_page_handles).wrapping_sub(1);
                while i > 0 {
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        (*VectorFixedArrayHandle::index_mut(&raw mut compaction_page_handles, i)).arrow().arrow()
                            as *mut TaggedArrayBase<FixedArray, Object>,
                        0,
                        TaggedObject::from_tagged_impl(
                            (*VectorFixedArrayHandle::index_mut(&raw mut compaction_page_handles, i - 1))
                                .deref()
                                .base
                                .base,
                        ),
                        DEFAULT_MODE,
                    );
                    i -= 1;
                }
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    root_array.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    0,
                    TaggedObject::from_tagged_impl(
                        (*VectorFixedArrayHandle::back_mut(&raw mut compaction_page_handles)).deref().base.base,
                    ),
                    DEFAULT_MODE,
                );
                check_all_objects_on_page(&raw const compaction_page_handles, to_be_aborted_page);
            }
            {
                // Add another page that is filled with {num_objects} objects of size
                // {object_size}.
                let _scope3 = rt::scoped(handles::HandleScope::new(isolate));
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(PagedSpaceBase::try_expand(
                                Heap::old_space(heap) as *mut PagedSpaceBase,
                                Heap::main_thread_local_heap(heap),
                                AllocationOrigin::Runtime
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
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                520,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                        return;
                    }
                }
                let num_objects: i32 = 2;
                let used_memory = object_size.wrapping_mul(num_objects);
                let mut page_to_fill_handles = rt::room!(VectorFixedArrayHandle);
                TestWithHeapInternals::create_padding(
                    &raw mut page_to_fill_handles,
                    this as *mut TestWithHeapInternals,
                    used_memory,
                    AllocationType::Old,
                    object_size,
                );
                let _page_to_fill_handles = rt::guard(&raw mut page_to_fill_handles);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(VectorFixedArrayHandle::empty(
                                &raw const page_to_fill_handles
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
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                525,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"page_to_fill_handles.empty()".as_ptr(),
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
                let page_to_fill = NormalPage::from_heap_object(
                    (*VectorFixedArrayHandle::front_mut(&raw mut page_to_fill_handles)).deref().base,
                );
                // We need to invoke GC without stack, otherwise no compaction is
                // performed.
                rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
                TestWithHeapInternals::set_force_oom(this as *mut TestWithHeapInternals, true);
                TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
                Heap::ensure_sweeping_completed(
                    heap,
                    SweepingForcedFinalizationMode::V8Only,
                    CompleteSweepingReason::Testing,
                );
                // The following check makes sure that we compacted "some" objects, while
                // leaving others in place.
                let mut in_place = true;
                let mut current = root_array;
                while <TaggedArrayBase<FixedArray, Object>>::get(
                    current.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    0,
                )
                .base
                .ne(ReadOnlyRoots::from_heap(heap).undefined_value().base.base.base)
                {
                    current = Handle::<FixedArray>::with_object(
                        cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<
                            FixedArray,
                            Object,
                        >>::get(
                            current.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            0,
                        )),
                        isolate,
                    );
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(is_fixed_array_heap_object(
                                    current.deref().base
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
                                    TestPartResultType::FatalFailure,
                                    string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                    546,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"IsFixedArray(*current)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    if NormalPage::from_heap_object(current.deref().base) != to_be_aborted_page {
                        in_place = false;
                    }
                    let on_aborted_page = NormalPage::from_heap_object(current.deref().base) == to_be_aborted_page;
                    let on_fill_page = NormalPage::from_heap_object(current.deref().base) == page_to_fill;
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(
                                    (in_place && on_aborted_page) || (!in_place && on_fill_page)
                                ),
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
                                    string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                    555,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"(in_place && on_aborted_page) || (!in_place && on_fill_page)".as_ptr(),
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
                // Check that we at least migrated one object, as otherwise the test would
                // not trigger.
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(in_place),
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
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                559,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"in_place".as_ptr(),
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
                check_invariants_of_aborted_page(to_be_aborted_page);
            }
        }
        Heap::remove_near_heap_limit_callback(
            heap,
            MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTestTestBodyClosure::to_fn(
                &raw const reset_oom,
            ),
            0,
        );
    }
}

pub static MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_INTRA_ABORTED_POINTERS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_compaction_partially_aborted_page_intra_aborted_pointers_test_test_info() {
    *MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_INTRA_ABORTED_POINTERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CompactionPartiallyAbortedPageIntraAbortedPointers".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 465)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 465), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 465), UniquePtrMarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest>, UniquePtrMarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest>(TestFactoryImpl::<MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest>::new_mark_compact_test_compaction_partially_aborted_page_intra_aborted_pointers_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTestTestBodyClosure {
    pub _empty: u8,
}

impl MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        Self::call(std::ptr::null::<Self>(), data, limit, p3)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        TestWithHeapInternals::set_force_oom(data as *mut TestWithHeapInternals, false);
        limit
    }
}

impl MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_INTRA_ABORTED_POINTERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTestVtable {
        destroy: MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest::destroy,
        delete: |p0| unsafe {
            MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkCompactTestCompactionPartiallyAbortedPageIntraAbortedPointersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.compact.to_bool() || FlagValues::SINGLE_GENERATION.to_bool() {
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
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let heap = Isolate::heap_mut(isolate);
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let objects_per_page: i32 = 10;
        let object_size = get_object_size(objects_per_page);
        let reset_oom =
            MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTestTestBodyClosure { _empty: 0 };
        Heap::add_near_heap_limit_callback(
            heap,
            MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTestTestBodyClosure::to_fn(
                &raw const reset_oom,
            ),
            this as *mut rt::c_void,
        );
        {
            let _scope1 = rt::scoped(handles::HandleScope::new(isolate));
            let root_array = FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                10,
                AllocationType::Old,
                AllocationHint::new(),
            );
            TestWithHeapInternals::seal_current_objects(this as *mut TestWithHeapInternals);
            let to_be_aborted_page: *mut NormalPage;
            {
                let _temporary_scope = rt::scoped(handles::HandleScope::new(isolate));
                // Fill another page with objects of size {object_size} (last one is
                // properly adjusted).
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(PagedSpaceBase::try_expand(
                                Heap::old_space(heap) as *mut PagedSpaceBase,
                                Heap::main_thread_local_heap(heap),
                                AllocationOrigin::Runtime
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
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                605,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                        return;
                    }
                }
                let mut compaction_page_handles = rt::room!(VectorFixedArrayHandle);
                TestWithHeapInternals::create_padding(
                    &raw mut compaction_page_handles,
                    this as *mut TestWithHeapInternals,
                    MemoryChunkLayout::allocatable_memory_in_data_page() as i32,
                    AllocationType::Old,
                    object_size,
                );
                let _compaction_page_handles = rt::guard(&raw mut compaction_page_handles);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(VectorFixedArrayHandle::empty(
                                &raw const compaction_page_handles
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
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                609,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"compaction_page_handles.empty()".as_ptr(),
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
                // Sanity check that we have enough space for linking up arrays.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_ge_u32_u32(
                        &raw mut gtest_ar,
                        c"compaction_page_handles.front()->length().value()".as_ptr(),
                        c"2u".as_ptr(),
                        SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
                            (*VectorFixedArrayHandle::front_mut(&raw mut compaction_page_handles)).arrow().arrow()
                                as *const FixedArrayBase,
                        )),
                        &2,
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
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(),
                                611,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                to_be_aborted_page = NormalPage::from_heap_object(
                    (*VectorFixedArrayHandle::front_mut(&raw mut compaction_page_handles)).deref().base,
                );
                BasePage::set_forced_evacuation_candidate_for_testing(to_be_aborted_page as *mut BasePage, true);
                let mut i = VectorFixedArrayHandle::size(&raw const compaction_page_handles).wrapping_sub(1);
                while i > 0 {
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        (*VectorFixedArrayHandle::index_mut(&raw mut compaction_page_handles, i)).arrow().arrow()
                            as *mut TaggedArrayBase<FixedArray, Object>,
                        0,
                        TaggedObject::from_tagged_impl(
                            (*VectorFixedArrayHandle::index_mut(&raw mut compaction_page_handles, i - 1))
                                .deref()
                                .base
                                .base,
                        ),
                        DEFAULT_MODE,
                    );
                    i -= 1;
                }
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    root_array.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    0,
                    TaggedObject::from_tagged_impl(
                        (*VectorFixedArrayHandle::back_mut(&raw mut compaction_page_handles)).deref().base.base,
                    ),
                    DEFAULT_MODE,
                );
                let new_space_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    1,
                    AllocationType::Young,
                    AllocationHint::new(),
                ));
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(HeapLayout::in_young_generation_heap_object(
                                new_space_array.deref().base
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
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                622,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"HeapLayout::InYoungGeneration(*new_space_array)".as_ptr(),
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
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    (*VectorFixedArrayHandle::front_mut(&raw mut compaction_page_handles)).arrow().arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    1,
                    TaggedObject::from_tagged_impl(new_space_array.deref().base.base),
                    DEFAULT_MODE,
                );
                check_all_objects_on_page(&raw const compaction_page_handles, to_be_aborted_page);
            }
            {
                // Add another page that is filled with {num_objects} objects of size
                // {object_size}.
                let _scope3 = rt::scoped(handles::HandleScope::new(isolate));
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(PagedSpaceBase::try_expand(
                                Heap::old_space(heap) as *mut PagedSpaceBase,
                                Heap::main_thread_local_heap(heap),
                                AllocationOrigin::Runtime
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
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                632,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"heap->old_space()->TryExpand(heap->main_thread_local_heap(), AllocationOrigin::kRuntime)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                        return;
                    }
                }
                let num_objects: i32 = 2;
                let used_memory = object_size.wrapping_mul(num_objects);
                let mut page_to_fill_handles = rt::room!(VectorFixedArrayHandle);
                TestWithHeapInternals::create_padding(
                    &raw mut page_to_fill_handles,
                    this as *mut TestWithHeapInternals,
                    used_memory,
                    AllocationType::Old,
                    object_size,
                );
                let _page_to_fill_handles = rt::guard(&raw mut page_to_fill_handles);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(VectorFixedArrayHandle::empty(
                                &raw const page_to_fill_handles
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
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                637,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"page_to_fill_handles.empty()".as_ptr(),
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
                let page_to_fill = NormalPage::from_heap_object(
                    (*VectorFixedArrayHandle::front_mut(&raw mut page_to_fill_handles)).deref().base,
                );
                // We need to invoke GC without stack, otherwise no compaction is
                // performed.
                rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
                TestWithHeapInternals::set_force_oom(this as *mut TestWithHeapInternals, true);
                TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
                Heap::ensure_sweeping_completed(
                    heap,
                    SweepingForcedFinalizationMode::V8Only,
                    CompleteSweepingReason::Testing,
                );
                // The following check makes sure that we compacted "some" objects, while
                // leaving others in place.
                let mut in_place = true;
                let mut current = root_array;
                while <TaggedArrayBase<FixedArray, Object>>::get(
                    current.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    0,
                )
                .base
                .ne(ReadOnlyRoots::from_heap(heap).undefined_value().base.base.base)
                {
                    current = Handle::<FixedArray>::with_object(
                        cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<
                            FixedArray,
                            Object,
                        >>::get(
                            current.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            0,
                        )),
                        isolate,
                    );
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(
                                    HeapLayout::in_young_generation_heap_object(current.deref().base)
                                ),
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
                                    string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                    658,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"HeapLayout::InYoungGeneration(*current)".as_ptr(),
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
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(is_fixed_array_heap_object(
                                    current.deref().base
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
                                    TestPartResultType::FatalFailure,
                                    string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                    659,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"IsFixedArray(*current)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                            return;
                        }
                    }
                    if NormalPage::from_heap_object(current.deref().base) != to_be_aborted_page {
                        in_place = false;
                    }
                    let on_aborted_page = NormalPage::from_heap_object(current.deref().base) == to_be_aborted_page;
                    let on_fill_page = NormalPage::from_heap_object(current.deref().base) == page_to_fill;
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(
                                    (in_place && on_aborted_page) || (!in_place && on_fill_page)
                                ),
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
                                    string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                    668,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"(in_place && on_aborted_page) || (!in_place && on_fill_page)".as_ptr(),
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
                // Check that we at least migrated one object, as otherwise the test would
                // not trigger.
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(in_place),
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
                                string_view::of(c"../../test/unittests/heap/mark-compact-unittest.cc"),
                                672,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"in_place".as_ptr(),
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
                check_invariants_of_aborted_page(to_be_aborted_page);
                // Allocate a new object in new space.
                let holder = FactoryBase::<Factory>::new_fixed_array(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    10,
                    AllocationType::Young,
                    AllocationHint::new(),
                );
                // Create a broken address that looks like a tagged pointer to a new space
                // object.
                let mut broken_address = HeapObject::address(holder.arrow().arrow() as *const HeapObject)
                    .wrapping_add((2 * TAGGED_SIZE) as usize)
                    .wrapping_add(1);
                // Convert it to a vector to create a string from it.
                let string_to_broken_address =
                    ConstVector::<u8>::with_data(&raw mut broken_address as *const u8, TAGGED_SIZE as usize);
                let mut string = Handle::<String>::new();
                loop {
                    // We know that the interesting slot will be on the aborted page and
                    // hence we allocate until we get our string on the aborted page.
                    // We used slot 1 in the fixed size array which corresponds to the
                    // the first word in the string. Since the first object definitely
                    // migrated we can just allocate until we hit the aborted page.
                    string = FactoryBase::<Factory>::new_string_from_one_byte(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        string_to_broken_address,
                        AllocationType::Old,
                    )
                    .to_handle_checked();
                    if NormalPage::from_heap_object(string.deref().base) == to_be_aborted_page {
                        break;
                    }
                }
                // If remembered set entries are not properly filtered/reset for aborted
                // pages we have now a broken address at an object slot in old space and
                // the following scavenge will crash.
                TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
            }
        }
        Heap::remove_near_heap_limit_callback(
            heap,
            MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTestTestBodyClosure::to_fn(
                &raw const reset_oom,
            ),
            0,
        );
    }
}

pub static MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_WITH_REMEMBERED_SET_ENTRIES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_mark_compact_test_compaction_partially_aborted_page_with_remembered_set_entries_test_test_info() {
    *MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_WITH_REMEMBERED_SET_ENTRIES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkCompactTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CompactionPartiallyAbortedPageWithRememberedSetEntries".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 567)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 567), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/mark-compact-unittest.cc".as_ptr(), 567), UniquePtrMarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest>, UniquePtrMarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest>(TestFactoryImpl::<MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest>::new_mark_compact_test_compaction_partially_aborted_page_with_remembered_set_entries_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTestTestBodyClosure {
    pub _empty: u8,
}

impl MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        Self::call(std::ptr::null::<Self>(), data, limit, p3)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut rt::c_void, limit: usize, p3: usize) -> usize {
        TestWithHeapInternals::set_force_oom(data as *mut TestWithHeapInternals, false);
        limit
    }
}

impl MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(MARK_COMPACT_TEST_COMPACTION_PARTIALLY_ABORTED_PAGE_WITH_REMEMBERED_SET_ENTRIES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTestVtable {
        destroy: MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest::destroy,
        delete: |p0| unsafe {
            MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkCompactTestCompactionPartiallyAbortedPageWithRememberedSetEntriesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
