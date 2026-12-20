// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/gc-callbacks-unittest.cc

use crate::include::v8_callbacks::{
    GCCallbackFlags, GCType, GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE, GC_CALLBACK_FLAG_LAST_RESORT, GC_TYPE_ALL,
    NO_GC_CALLBACK_FLAGS,
};
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{Object, READ_ONLY};
use crate::include::v8_primitive::{Integer, Name, String};
use crate::include::v8_value::Value;
use crate::lib::functional::function_7;
use crate::lib::memory::{
    UniquePtrGCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest,
    UniquePtrGCCallbackFlagsTestCollectAllAvailableGarbageTest,
    UniquePtrGCCallbacksTestDisallowJSObjectModificationTest, UniquePtrGCCallbacksTestGCCallbacksTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::VectorFixedArrayHandle;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl, cmp_eq_impl_ptr_ptr, v8_fatal};
use crate::src::common::globals::GarbageCollectionReason;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::cast;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_weak_refs::Call;
use crate::src::objects::objects::PropertyNormalizationMode;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_usize_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_gc_callbacks_test, get_type_id_test_with_heap_internals_and_context,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin,
};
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
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTest {
    pub base: TestWithHeapInternalsAndContext,
    pub gc_callbacks_isolate: *mut Isolate,
    pub prologue_call_count: i32,
    pub epilogue_call_count: i32,
    pub prologue_call_count_second: i32,
    pub epilogue_call_count_second: i32,
    pub prologue_call_count_alloc: i32,
    pub epilogue_call_count_alloc: i32,
}

impl GCCallbacksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(GC_CALLBACKS_TEST_VTABLE);
        (*this).gc_callbacks_isolate = std::ptr::null_mut::<Isolate>();
        (*this).prologue_call_count = 0;
        (*this).epilogue_call_count = 0;
        (*this).prologue_call_count_second = 0;
        (*this).epilogue_call_count_second = 0;
        (*this).prologue_call_count_alloc = 0;
        (*this).epilogue_call_count_alloc = 0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }

    #[inline]
    pub unsafe fn prologue_callback_alloc(isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let _cmp = cmp_eq_impl(flags, NO_GC_CALLBACK_FLAGS);
        rt::check!(_cmp, v8_fatal, c"flags == v8::kNoGCCallbackFlags");
        let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>((**CURRENT_TEST.p()).gc_callbacks_isolate, isolate);
        rt::check!(_cmp, v8_fatal, c"current_test_->gc_callbacks_isolate_ == isolate");
        let p = &raw mut (**CURRENT_TEST.p()).prologue_call_count_alloc;
        *p = (*p).wrapping_add(1);
        if !FlagValues::SINGLE_GENERATION.to_bool() {
            // Simulate full heap to see if we will reenter this callback
            TestWithHeapInternals::simulate_full_space_new_space(
                *CURRENT_TEST.p() as *mut TestWithHeapInternals,
                Heap::new_space(TestWithHeapInternals::heap(*CURRENT_TEST.p() as *const TestWithHeapInternals)),
                std::ptr::null_mut::<VectorFixedArrayHandle>(),
            );
        }
        let obj = Object::make(isolate);
        check!(!obj.base.base.is_empty(), c"!obj.IsEmpty()");
        TestWithHeapInternals::invoke_atomic_major_gc(*CURRENT_TEST.p() as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn epilogue_callback_alloc(isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let _cmp = cmp_eq_impl(flags, NO_GC_CALLBACK_FLAGS);
        rt::check!(_cmp, v8_fatal, c"flags == v8::kNoGCCallbackFlags");
        let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>((**CURRENT_TEST.p()).gc_callbacks_isolate, isolate);
        rt::check!(_cmp, v8_fatal, c"current_test_->gc_callbacks_isolate_ == isolate");
        let p = &raw mut (**CURRENT_TEST.p()).epilogue_call_count_alloc;
        *p = (*p).wrapping_add(1);
        if !FlagValues::SINGLE_GENERATION.to_bool() {
            // Simulate full heap to see if we will reenter this callback
            TestWithHeapInternals::simulate_full_space_new_space(
                *CURRENT_TEST.p() as *mut TestWithHeapInternals,
                Heap::new_space(TestWithHeapInternals::heap(*CURRENT_TEST.p() as *const TestWithHeapInternals)),
                std::ptr::null_mut::<VectorFixedArrayHandle>(),
            );
        }
        let obj = Object::make(isolate);
        check!(!obj.base.base.is_empty(), c"!obj.IsEmpty()");
        TestWithHeapInternals::invoke_atomic_major_gc(*CURRENT_TEST.p() as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn prologue_callback(isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        let _cmp = cmp_eq_impl(flags, NO_GC_CALLBACK_FLAGS);
        rt::check!(_cmp, v8_fatal, c"flags == v8::kNoGCCallbackFlags");
        let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>((**CURRENT_TEST.p()).gc_callbacks_isolate, isolate);
        rt::check!(_cmp, v8_fatal, c"current_test_->gc_callbacks_isolate_ == isolate");
        let p = &raw mut (**CURRENT_TEST.p()).prologue_call_count;
        *p = (*p).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn epilogue_callback(isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        let _cmp = cmp_eq_impl(flags, NO_GC_CALLBACK_FLAGS);
        rt::check!(_cmp, v8_fatal, c"flags == v8::kNoGCCallbackFlags");
        let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>((**CURRENT_TEST.p()).gc_callbacks_isolate, isolate);
        rt::check!(_cmp, v8_fatal, c"current_test_->gc_callbacks_isolate_ == isolate");
        let p = &raw mut (**CURRENT_TEST.p()).epilogue_call_count;
        *p = (*p).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn prologue_callback_second(isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        let _cmp = cmp_eq_impl(flags, NO_GC_CALLBACK_FLAGS);
        rt::check!(_cmp, v8_fatal, c"flags == v8::kNoGCCallbackFlags");
        let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>((**CURRENT_TEST.p()).gc_callbacks_isolate, isolate);
        rt::check!(_cmp, v8_fatal, c"current_test_->gc_callbacks_isolate_ == isolate");
        let p = &raw mut (**CURRENT_TEST.p()).prologue_call_count_second;
        *p = (*p).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn epilogue_callback_second(isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        let _cmp = cmp_eq_impl(flags, NO_GC_CALLBACK_FLAGS);
        rt::check!(_cmp, v8_fatal, c"flags == v8::kNoGCCallbackFlags");
        let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>((**CURRENT_TEST.p()).gc_callbacks_isolate, isolate);
        rt::check!(_cmp, v8_fatal, c"current_test_->gc_callbacks_isolate_ == isolate");
        let p = &raw mut (**CURRENT_TEST.p()).epilogue_call_count_second;
        *p = (*p).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) {
        Test::set_up(this as *mut Test);
        *CURRENT_TEST.p() = this;
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {
        *CURRENT_TEST.p() = std::ptr::null_mut::<Self>();
        Test::tear_down(this as *mut Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestVtable {
    pub destroy: unsafe fn(*mut GCCallbacksTest),
    pub delete: unsafe fn(*mut GCCallbacksTest),
    pub set_up: unsafe fn(*mut GCCallbacksTest),
    pub tear_down: unsafe fn(*mut GCCallbacksTest),
    pub test_body: unsafe fn(*mut GCCallbacksTest),
    pub setup: unsafe fn(*mut GCCallbacksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_CALLBACKS_TEST_VTABLE: rt::Const<(rt::VTable<GCCallbacksTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCCallbacksTestVtable {
        destroy: GCCallbacksTest::destroy,
        delete: |p0| unsafe {
            GCCallbacksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: GCCallbacksTest::set_up,
        tear_down: GCCallbacksTest::tear_down,
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static CURRENT_TEST: rt::Global<*mut GCCallbacksTest> = rt::Global::new(std::ptr::null_mut::<GCCallbacksTest>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestGCCallbacksTest {
    pub base: GCCallbacksTest,
}

impl GCCallbacksTestGCCallbacksTest {
    pub unsafe fn test_body(this: *mut Self) {
        // For simulate_full_space in prologue_callback_alloc and epilogue_callback_alloc.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        ) as *mut Isolate;
        (*this).base.gc_callbacks_isolate = isolate;
        Isolate::add_gc_prologue_callback(isolate, Some(GCCallbacksTest::prologue_callback), GC_TYPE_ALL);
        Isolate::add_gc_epilogue_callback(isolate, Some(GCCallbacksTest::epilogue_callback), GC_TYPE_ALL);
        check_eq!(0, (*this).base.prologue_call_count, c"0 == prologue_call_count_");
        check_eq!(0, (*this).base.epilogue_call_count, c"0 == epilogue_call_count_");
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check_eq!(1, (*this).base.prologue_call_count, c"1 == prologue_call_count_");
        check_eq!(1, (*this).base.epilogue_call_count, c"1 == epilogue_call_count_");
        Isolate::add_gc_prologue_callback(isolate, Some(GCCallbacksTest::prologue_callback_second), GC_TYPE_ALL);
        Isolate::add_gc_epilogue_callback(isolate, Some(GCCallbacksTest::epilogue_callback_second), GC_TYPE_ALL);
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check_eq!(2, (*this).base.prologue_call_count, c"2 == prologue_call_count_");
        check_eq!(2, (*this).base.epilogue_call_count, c"2 == epilogue_call_count_");
        check_eq!(1, (*this).base.prologue_call_count_second, c"1 == prologue_call_count_second_");
        check_eq!(1, (*this).base.epilogue_call_count_second, c"1 == epilogue_call_count_second_");
        Isolate::remove_gc_prologue_callback(isolate, Some(GCCallbacksTest::prologue_callback));
        Isolate::remove_gc_epilogue_callback(isolate, Some(GCCallbacksTest::epilogue_callback));
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check_eq!(2, (*this).base.prologue_call_count, c"2 == prologue_call_count_");
        check_eq!(2, (*this).base.epilogue_call_count, c"2 == epilogue_call_count_");
        check_eq!(2, (*this).base.prologue_call_count_second, c"2 == prologue_call_count_second_");
        check_eq!(2, (*this).base.epilogue_call_count_second, c"2 == epilogue_call_count_second_");
        Isolate::remove_gc_prologue_callback(isolate, Some(GCCallbacksTest::prologue_callback_second));
        Isolate::remove_gc_epilogue_callback(isolate, Some(GCCallbacksTest::epilogue_callback_second));
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check_eq!(2, (*this).base.prologue_call_count, c"2 == prologue_call_count_");
        check_eq!(2, (*this).base.epilogue_call_count, c"2 == epilogue_call_count_");
        check_eq!(2, (*this).base.prologue_call_count_second, c"2 == prologue_call_count_second_");
        check_eq!(2, (*this).base.epilogue_call_count_second, c"2 == epilogue_call_count_second_");
        check_eq!(0, (*this).base.prologue_call_count_alloc, c"0 == prologue_call_count_alloc_");
        check_eq!(0, (*this).base.epilogue_call_count_alloc, c"0 == epilogue_call_count_alloc_");
        Isolate::add_gc_prologue_callback(isolate, Some(GCCallbacksTest::prologue_callback_alloc), GC_TYPE_ALL);
        Isolate::add_gc_epilogue_callback(isolate, Some(GCCallbacksTest::epilogue_callback_alloc), GC_TYPE_ALL);
        TestWithHeapInternals::invoke_atomic_major_gc(this as *mut TestWithHeapInternals);
        check_eq!(1, (*this).base.prologue_call_count_alloc, c"1 == prologue_call_count_alloc_");
        check_eq!(1, (*this).base.epilogue_call_count_alloc, c"1 == epilogue_call_count_alloc_");
        Isolate::remove_gc_prologue_callback(isolate, Some(GCCallbacksTest::prologue_callback_alloc));
        Isolate::remove_gc_epilogue_callback(isolate, Some(GCCallbacksTest::epilogue_callback_alloc));
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"GCCallbacksTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"GCCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                121,
            ))
            .0,
            get_type_id_gc_callbacks_test(),
            SuiteApiResolver::<GCCallbacksTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<GCCallbacksTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrGCCallbacksTestGCCallbacksTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<GCCallbacksTestGCCallbacksTest>,
                    UniquePtrGCCallbacksTestGCCallbacksTest,
                >(
                    TestFactoryImpl::<GCCallbacksTestGCCallbacksTest>::new_gc_callbacks_test_gc_callbacks_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl GCCallbacksTestGCCallbacksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCCallbacksTest::construct(this as *mut GCCallbacksTest);
        *(this as *mut *const rt::Table) = rt::table!(GC_CALLBACKS_TEST_GC_CALLBACKS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCCallbacksTest::destroy(this as *mut GCCallbacksTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestGCCallbacksTestVtable {
    pub destroy: unsafe fn(*mut GCCallbacksTestGCCallbacksTest),
    pub delete: unsafe fn(*mut GCCallbacksTestGCCallbacksTest),
    pub set_up: unsafe fn(*mut GCCallbacksTestGCCallbacksTest),
    pub tear_down: unsafe fn(*mut GCCallbacksTestGCCallbacksTest),
    pub test_body: unsafe fn(*mut GCCallbacksTestGCCallbacksTest),
    pub setup: unsafe fn(*mut GCCallbacksTestGCCallbacksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_CALLBACKS_TEST_GC_CALLBACKS_TEST_VTABLE: rt::Const<(rt::VTable<GCCallbacksTestGCCallbacksTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCCallbacksTestGCCallbacksTestVtable {
            destroy: GCCallbacksTestGCCallbacksTest::destroy,
            delete: |p0| unsafe {
                GCCallbacksTestGCCallbacksTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { GCCallbacksTest::set_up(p0 as *mut GCCallbacksTest) },
            tear_down: |p0| unsafe { GCCallbacksTest::tear_down(p0 as *mut GCCallbacksTest) },
            test_body: GCCallbacksTestGCCallbacksTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestDisallowJSObjectModificationTest {
    pub base: GCCallbacksTest,
}

impl GCCallbacksTestDisallowJSObjectModificationTest {
    pub unsafe fn test_body(this: *mut Self) {
        // `v8_unittests` runs death tests in "threadsafe" mode, which re-spawns the
        // process and re-runs the test from `main()` for every
        // `EXPECT_DEATH_IF_SUPPORTED` check. Ensure `i::v8_flags.hard_abort = true`
        // so each expected `CHECK` failure terminates immediately without `abort()` /
        // core-dump overhead.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).hard_abort, true);
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut context = Isolate::get_current_context(isolate);
        let mut existing_key = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::new_string(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
            c"existing".as_ptr(),
        );
        let mut new_key = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::new_string(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
            c"new_prop".as_ptr(),
        );
        let mut value = Local::<Value>::from_local_integer(Integer::make(isolate, 42));
        let mut fast_obj = Object::make(isolate);
        check!(
            Maybe::<bool>::from_just_move(&mut Object::create_data_property(
                Local::<Object>::arrow(&raw const fast_obj),
                context,
                Local::<Name>::from_local(existing_key),
                value
            )),
            c"fast_obj->CreateDataProperty(context, existing_key, value).FromJust()"
        );
        check!(
            JSReceiver::has_fast_properties(
                Utils::open_direct_handle_object(Local::<Object>::deref(&raw const fast_obj)).arrow().arrow().arrow()
            ),
            c"Utils::OpenDirectHandle(*fast_obj)->HasFastProperties()"
        );
        let mut dict_obj = Object::make(isolate);
        check!(
            Maybe::<bool>::from_just_move(&mut Object::create_data_property(
                Local::<Object>::arrow(&raw const dict_obj),
                context,
                Local::<Name>::from_local(existing_key),
                value
            )),
            c"dict_obj->CreateDataProperty(context, existing_key, value).FromJust()"
        );
        JSObject::normalize_properties(WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>), cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(Utils::open_direct_handle_object(Local::<Object>::deref(&raw const dict_obj))), PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES, 0, c"test".as_ptr());
        check!(
            !JSReceiver::has_fast_properties(
                Utils::open_direct_handle_object(Local::<Object>::deref(&raw const dict_obj)).arrow().arrow().arrow()
            ),
            c"!Utils::OpenDirectHandle(*dict_obj)->HasFastProperties()"
        );
        let mut prologue_count: usize = 0;
        let mut epilogue_count: usize = 0;
        rt::object!(
            function_7<*mut Isolate, GCType>,
            on_prologue = <function_7<*mut Isolate, GCType>>::construct::<
                GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
            >(GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure {
                fast_obj: &raw mut fast_obj,
                context: &raw mut context,
                new_key: &raw mut new_key,
                value: &raw mut value,
                existing_key: &raw mut existing_key,
                dict_obj: &raw mut dict_obj,
                prologue_count: &raw mut prologue_count
            })
        );
        rt::object!(
            function_7<*mut Isolate, GCType>,
            on_epilogue = <function_7<*mut Isolate, GCType>>::construct::<
                GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
            >(GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2 {
                fast_obj: &raw mut fast_obj,
                context: &raw mut context,
                new_key: &raw mut new_key,
                value: &raw mut value,
                epilogue_count: &raw mut epilogue_count
            })
        );
        let callback_thunk = GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_3 { _empty: 0 };
        Isolate::add_gc_prologue_callback_void(
            isolate,
            GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_3::to_fn(&raw const callback_thunk),
            on_prologue as *mut rt::c_void,
            GC_TYPE_ALL,
        );
        Isolate::add_gc_epilogue_callback_void(
            isolate,
            GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_3::to_fn(&raw const callback_thunk),
            on_epilogue as *mut rt::c_void,
            GC_TYPE_ALL,
        );
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        Isolate::remove_gc_prologue_callback_with_data(
            isolate,
            GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_3::to_fn(&raw const callback_thunk),
            on_prologue as *mut rt::c_void,
        );
        Isolate::remove_gc_epilogue_callback_with_data(
            isolate,
            GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_3::to_fn(&raw const callback_thunk),
            on_epilogue as *mut rt::c_void,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"prologue_count".as_ptr(),
                &1,
                &raw const prologue_count,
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"epilogue_count".as_ptr(),
                &1,
                &raw const epilogue_count,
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_CALLBACKS_TEST_DISALLOW_JS_OBJECT_MODIFICATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_callbacks_test_disallow_js_object_modification_test_test_info() {
    *GC_CALLBACKS_TEST_DISALLOW_JS_OBJECT_MODIFICATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"GCCallbacksTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DisallowJSObjectModification".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 166)).0, get_type_id_gc_callbacks_test(), SuiteApiResolver::<GCCallbacksTest>::get_set_up_case_or_suite(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), 166), SuiteApiResolver::<GCCallbacksTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), 166), UniquePtrGCCallbacksTestDisallowJSObjectModificationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<GCCallbacksTestDisallowJSObjectModificationTest>, UniquePtrGCCallbacksTestDisallowJSObjectModificationTest>(TestFactoryImpl::<GCCallbacksTestDisallowJSObjectModificationTest>::new_gc_callbacks_test_disallow_js_object_modification_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure {
    pub fast_obj: *mut Local<Object>,
    pub context: *mut Local<Context>,
    pub new_key: *mut Local<String>,
    pub value: *mut Local<Value>,
    pub existing_key: *mut Local<String>,
    pub dict_obj: *mut Local<Object>,
    pub prologue_count: *mut usize,
}

impl GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut Isolate, p2: GCType, p3: GCCallbackFlags) {
        let mut jump: i32 = 0;
        // Adding a new property to a fast-mode JSObject.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"fast_obj->CreateDataProperty(context, new_key, value).Check()".as_ptr(),
                        {
                            make_death_test_matcher(
                                t.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        208,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                Object::create_data_property(
                                    Local::<Object>::arrow((*this).fast_obj),
                                    *(*this).context,
                                    Local::<Name>::from_local(*(*this).new_key),
                                    *(*this).value,
                                )
                                .check();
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        208,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
        // Adding an indexed element to a fast-mode JSObject.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"fast_obj->CreateDataProperty(context, 0, value).Check()".as_ptr(),
                        {
                            make_death_test_matcher(
                                t.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        212,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                Object::create_data_property_u32(
                                    Local::<Object>::arrow((*this).fast_obj),
                                    *(*this).context,
                                    0,
                                    *(*this).value,
                                )
                                .check();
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        212,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
        // Reconfiguring an existing property on a fast-mode JSObject.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"fast_obj->DefineOwnProperty(context, existing_key, value, v8::ReadOnly) .Check()".as_ptr(),
                        {
                            make_death_test_matcher(
                                t.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        217,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 3;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 3;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                Object::define_own_property(
                                    Local::<Object>::arrow((*this).fast_obj),
                                    *(*this).context,
                                    Local::<Name>::from_local(*(*this).existing_key),
                                    *(*this).value,
                                    READ_ONLY,
                                )
                                .check();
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        217,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
        // Deleting a property from a fast-mode JSObject.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"fast_obj->Delete(context, existing_key).Check()".as_ptr(),
                        {
                            make_death_test_matcher(
                                t.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        220,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 4;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 4;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                Object::delete(
                                    Local::<Object>::arrow((*this).fast_obj),
                                    *(*this).context,
                                    Local::<Value>::from_local(*(*this).existing_key),
                                )
                                .check();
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        220,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
        // Adding a property to a dictionary-mode JSObject.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"dict_obj->CreateDataProperty(context, new_key, value).Check()".as_ptr(),
                        {
                            make_death_test_matcher(
                                t.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        224,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 5;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 5;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                Object::create_data_property(
                                    Local::<Object>::arrow((*this).dict_obj),
                                    *(*this).context,
                                    Local::<Name>::from_local(*(*this).new_key),
                                    *(*this).value,
                                )
                                .check();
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        224,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
        // Deleting a property from a dictionary-mode JSObject.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"dict_obj->Delete(context, existing_key).Check()".as_ptr(),
                        {
                            make_death_test_matcher(
                                t.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        227,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 6;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 6;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                Object::delete(
                                    Local::<Object>::arrow((*this).dict_obj),
                                    *(*this).context,
                                    Local::<Value>::from_local(*(*this).existing_key),
                                )
                                .check();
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        227,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
        *(*this).prologue_count = (*(*this).prologue_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2 {
    pub fast_obj: *mut Local<Object>,
    pub context: *mut Local<Context>,
    pub new_key: *mut Local<String>,
    pub value: *mut Local<Value>,
    pub epilogue_count: *mut usize,
}

impl GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut Isolate, p2: GCType, p3: GCCallbackFlags) {
        let mut jump: i32 = 0;
        // Run a single representative check in epilogue to avoid spawning 6 more
        // "threadsafe" death-test subprocesses.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"fast_obj->CreateDataProperty(context, new_key, value).Check()".as_ptr(),
                        {
                            make_death_test_matcher(
                                t.p(),
                                c"Check failed: AllowJSObjectModification::IsAllowed".as_ptr(),
                            );
                            t.live()
                        },
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        235,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                Object::create_data_property(
                                    Local::<Object>::arrow((*this).fast_obj),
                                    *(*this).context,
                                    Local::<Name>::from_local(*(*this).new_key),
                                    *(*this).value,
                                )
                                .check();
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        235,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
        *(*this).epilogue_count = (*(*this).epilogue_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_3 {
    pub _empty: u8,
}

impl GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut Isolate, type_: GCType, flags: GCCallbackFlags, data: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), isolate, type_, flags, data);
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        isolate: *mut Isolate,
        type_: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        let fn_ = data as *mut function_7<*mut Isolate, GCType>;
        <function_7<*mut Isolate, GCType>>::call(fn_, isolate, type_, flags);
    }
}

impl GCCallbacksTestDisallowJSObjectModificationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCCallbacksTest::construct(this as *mut GCCallbacksTest);
        *(this as *mut *const rt::Table) = rt::table!(GC_CALLBACKS_TEST_DISALLOW_JS_OBJECT_MODIFICATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCCallbacksTest::destroy(this as *mut GCCallbacksTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestDisallowJSObjectModificationTestVtable {
    pub destroy: unsafe fn(*mut GCCallbacksTestDisallowJSObjectModificationTest),
    pub delete: unsafe fn(*mut GCCallbacksTestDisallowJSObjectModificationTest),
    pub set_up: unsafe fn(*mut GCCallbacksTestDisallowJSObjectModificationTest),
    pub tear_down: unsafe fn(*mut GCCallbacksTestDisallowJSObjectModificationTest),
    pub test_body: unsafe fn(*mut GCCallbacksTestDisallowJSObjectModificationTest),
    pub setup: unsafe fn(*mut GCCallbacksTestDisallowJSObjectModificationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_CALLBACKS_TEST_DISALLOW_JS_OBJECT_MODIFICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<GCCallbacksTestDisallowJSObjectModificationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCCallbacksTestDisallowJSObjectModificationTestVtable {
        destroy: GCCallbacksTestDisallowJSObjectModificationTest::destroy,
        delete: |p0| unsafe {
            GCCallbacksTestDisallowJSObjectModificationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { GCCallbacksTest::set_up(p0 as *mut GCCallbacksTest) },
        tear_down: |p0| unsafe { GCCallbacksTest::tear_down(p0 as *mut GCCallbacksTest) },
        test_body: GCCallbacksTestDisallowJSObjectModificationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure as Call<*mut Isolate, GCType, GCCallbackFlags>: call(this: *const Self, p1: *mut Isolate, p2: GCType, p3: GCCallbackFlags) = Self::call);
rt::forward!(GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2 as Call<*mut Isolate, GCType, GCCallbackFlags>: call(this: *const Self, p1: *mut Isolate, p2: GCType, p3: GCCallbackFlags) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallbackScope {
    pub isolate: *mut Isolate,
    pub prologue: function_7<*mut Isolate, GCType>,
    pub epilogue: function_7<*mut Isolate, GCType>,
}

impl CallbackScope {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        prologue: *mut function_7<*mut Isolate, GCType>,
        epilogue: *mut function_7<*mut Isolate, GCType>,
    ) {
        (*this).isolate = isolate;
        (*this).prologue = <function_7<*mut Isolate, GCType>>::new_copy(prologue);
        (*this).epilogue = <function_7<*mut Isolate, GCType>>::new_copy(epilogue);
        Isolate::add_gc_prologue_callback_void(
            (*this).isolate,
            Some(Self::prologue_callback),
            this as *mut rt::c_void,
            GC_TYPE_ALL,
        );
        Isolate::add_gc_epilogue_callback_void(
            (*this).isolate,
            Some(Self::epilogue_callback),
            this as *mut rt::c_void,
            GC_TYPE_ALL,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Isolate::remove_gc_prologue_callback_with_data(
            (*this).isolate,
            Some(Self::prologue_callback),
            this as *mut rt::c_void,
        );
        Isolate::remove_gc_epilogue_callback_with_data(
            (*this).isolate,
            Some(Self::epilogue_callback),
            this as *mut rt::c_void,
        );
        <function_7<*mut Isolate, GCType>>::destroy(&raw mut (*this).epilogue);
        <function_7<*mut Isolate, GCType>>::destroy(&raw mut (*this).prologue);
    }

    #[inline]
    pub unsafe fn prologue_callback(
        isolate: *mut Isolate,
        gc_type: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        <function_7<*mut Isolate, GCType>>::call(&raw const (*(data as *mut Self)).prologue, isolate, gc_type, flags);
    }

    #[inline]
    pub unsafe fn epilogue_callback(
        isolate: *mut Isolate,
        gc_type: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        <function_7<*mut Isolate, GCType>>::call(&raw const (*(data as *mut Self)).epilogue, isolate, gc_type, flags);
    }
}

impl rt::Destroy for CallbackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallbackScope) { CallbackScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTestCollectAllAvailableGarbageTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl GCCallbackFlagsTestCollectAllAvailableGarbageTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let mut prologue_count: usize = 0;
        let mut epilogue_count: usize = 0;
        rt::local!(callback_scope, CallbackScope);
        {
            rt::temp!(t, function_7<*mut Isolate, GCType>);
            rt::temp!(t_2, function_7<*mut Isolate, GCType>);
            CallbackScope::construct(
                callback_scope,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                {
                    <function_7<*mut Isolate, GCType>>::construct::<
                        GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure,
                    >(
                        t.p(),
                        GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure {
                            prologue_count: &raw mut prologue_count,
                        },
                    );
                    t.live()
                },
                {
                    <function_7<*mut Isolate, GCType>>::construct::<
                        GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2,
                    >(
                        t_2.p(),
                        GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2 {
                            epilogue_count: &raw mut epilogue_count,
                        },
                    );
                    t_2.live()
                },
            );
        }
        let _callback_scope = rt::guard(callback_scope);
        Heap::collect_all_available_garbage(
            isolate::Isolate::heap_mut(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            )),
            GarbageCollectionReason::HeapProfiler,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_u32(
                &raw mut gtest_ar,
                c"prologue_count".as_ptr(),
                c"0u".as_ptr(),
                &raw const prologue_count,
                &0,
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        317,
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
                c"prologue_count".as_ptr(),
                c"epilogue_count".as_ptr(),
                &raw const prologue_count,
                &raw const epilogue_count,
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_callback_flags_test_collect_all_available_garbage_test_test_info() {
    *GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"GCCallbackFlagsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CollectAllAvailableGarbage".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 294)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), 294), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), 294), UniquePtrGCCallbackFlagsTestCollectAllAvailableGarbageTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<GCCallbackFlagsTestCollectAllAvailableGarbageTest>, UniquePtrGCCallbackFlagsTestCollectAllAvailableGarbageTest>(TestFactoryImpl::<GCCallbackFlagsTestCollectAllAvailableGarbageTest>::new_gc_callback_flags_test_collect_all_available_garbage_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure {
    pub prologue_count: *mut usize,
}

impl GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_i32(
                        (flags & GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE) as i32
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
                        string_view::of(c"../../test/unittests/api/gc-callbacks-unittest.cc"),
                        304,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagCollectAllAvailableGarbage".as_ptr(),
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
                    assertion_result: AssertionResult::from_i32((flags & GC_CALLBACK_FLAG_LAST_RESORT) as i32),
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
                        string_view::of(c"../../test/unittests/api/gc-callbacks-unittest.cc"),
                        305,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagLastResort".as_ptr(),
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
        *(*this).prologue_count = (*(*this).prologue_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2 {
    pub epilogue_count: *mut usize,
}

impl GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_i32(
                        (flags & GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE) as i32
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
                        string_view::of(c"../../test/unittests/api/gc-callbacks-unittest.cc"),
                        310,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagCollectAllAvailableGarbage".as_ptr(),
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
                    assertion_result: AssertionResult::from_i32((flags & GC_CALLBACK_FLAG_LAST_RESORT) as i32),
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
                        string_view::of(c"../../test/unittests/api/gc-callbacks-unittest.cc"),
                        311,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagLastResort".as_ptr(),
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
        *(*this).epilogue_count = (*(*this).epilogue_count).wrapping_add(1);
    }
}

impl GCCallbackFlagsTestCollectAllAvailableGarbageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTestCollectAllAvailableGarbageTestVtable {
    pub destroy: unsafe fn(*mut GCCallbackFlagsTestCollectAllAvailableGarbageTest),
    pub delete: unsafe fn(*mut GCCallbackFlagsTestCollectAllAvailableGarbageTest),
    pub set_up: unsafe fn(*mut GCCallbackFlagsTestCollectAllAvailableGarbageTest),
    pub tear_down: unsafe fn(*mut GCCallbackFlagsTestCollectAllAvailableGarbageTest),
    pub test_body: unsafe fn(*mut GCCallbackFlagsTestCollectAllAvailableGarbageTest),
    pub setup: unsafe fn(*mut GCCallbackFlagsTestCollectAllAvailableGarbageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCCallbackFlagsTestCollectAllAvailableGarbageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCCallbackFlagsTestCollectAllAvailableGarbageTestVtable {
        destroy: GCCallbackFlagsTestCollectAllAvailableGarbageTest::destroy,
        delete: |p0| unsafe {
            GCCallbackFlagsTestCollectAllAvailableGarbageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCCallbackFlagsTestCollectAllAvailableGarbageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure as Call<*mut Isolate, GCType, GCCallbackFlags>: call(this: *const Self, isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) = Self::call);
rt::forward!(GCCallbackFlagsTestCollectAllAvailableGarbageTestTestBodyClosure_2 as Call<*mut Isolate, GCType, GCCallbackFlags>: call(this: *const Self, isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let mut prologue_count: usize = 0;
        let mut epilogue_count: usize = 0;
        rt::local!(callback_scope, CallbackScope);
        {
            rt::temp!(t, function_7<*mut Isolate, GCType>);
            rt::temp!(t_2, function_7<*mut Isolate, GCType>);
            CallbackScope::construct(
                callback_scope,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                {
                    <function_7<*mut Isolate, GCType>>::construct::<
                        GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure,
                    >(
                        t.p(),
                        GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure {
                            prologue_count: &raw mut prologue_count,
                        },
                    );
                    t.live()
                },
                {
                    <function_7<*mut Isolate, GCType>>::construct::<
                        GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2,
                    >(
                        t_2.p(),
                        GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2 {
                            epilogue_count: &raw mut epilogue_count,
                        },
                    );
                    t_2.live()
                },
            );
        }
        let _callback_scope = rt::guard(callback_scope);
        Heap::collect_all_available_garbage(
            isolate::Isolate::heap_mut(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            )),
            GarbageCollectionReason::LastResort,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_u32(
                &raw mut gtest_ar,
                c"prologue_count".as_ptr(),
                c"0u".as_ptr(),
                &raw const prologue_count,
                &0,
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        344,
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
                c"prologue_count".as_ptr(),
                c"epilogue_count".as_ptr(),
                &raw const prologue_count,
                &raw const epilogue_count,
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
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(),
                        345,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_AND_LAST_RESORT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_gc_callback_flags_test_collect_all_available_garbage_and_last_resort_test_test_info() {
    *GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_AND_LAST_RESORT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"GCCallbackFlagsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CollectAllAvailableGarbageAndLastResort".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 321)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), 321), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/gc-callbacks-unittest.cc".as_ptr(), 321), UniquePtrGCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest>, UniquePtrGCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest>(TestFactoryImpl::<GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest>::new_gc_callback_flags_test_collect_all_available_garbage_and_last_resort_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure {
    pub prologue_count: *mut usize,
}

impl GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_i32(
                        (flags & GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE) as i32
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
                        string_view::of(c"../../test/unittests/api/gc-callbacks-unittest.cc"),
                        331,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagCollectAllAvailableGarbage".as_ptr(),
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
                    assertion_result: AssertionResult::from_i32((flags & GC_CALLBACK_FLAG_LAST_RESORT) as i32),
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
                        string_view::of(c"../../test/unittests/api/gc-callbacks-unittest.cc"),
                        332,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagLastResort".as_ptr(),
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
        *(*this).prologue_count = (*(*this).prologue_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2 {
    pub epilogue_count: *mut usize,
}

impl GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_i32(
                        (flags & GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE) as i32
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
                        string_view::of(c"../../test/unittests/api/gc-callbacks-unittest.cc"),
                        337,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagCollectAllAvailableGarbage".as_ptr(),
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
                    assertion_result: AssertionResult::from_i32((flags & GC_CALLBACK_FLAG_LAST_RESORT) as i32),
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
                        string_view::of(c"../../test/unittests/api/gc-callbacks-unittest.cc"),
                        338,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flags & GCCallbackFlags::kGCCallbackFlagLastResort".as_ptr(),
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
        *(*this).epilogue_count = (*(*this).epilogue_count).wrapping_add(1);
    }
}

impl GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_AND_LAST_RESORT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestVtable {
    pub destroy: unsafe fn(*mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest),
    pub delete: unsafe fn(*mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest),
    pub set_up: unsafe fn(*mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest),
    pub tear_down: unsafe fn(*mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest),
    pub test_body: unsafe fn(*mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest),
    pub setup: unsafe fn(
        *mut GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_AND_LAST_RESORT_TEST_VTABLE: rt::Const<(
    rt::VTable<GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestVtable {
        destroy: GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest::destroy,
        delete: |p0| unsafe {
            GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure as Call<*mut Isolate, GCType, GCCallbackFlags>: call(this: *const Self, isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) = Self::call);
rt::forward!(GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestTestBodyClosure_2 as Call<*mut Isolate, GCType, GCCallbackFlags>: call(this: *const Self, isolate: *mut Isolate, p2: GCType, flags: GCCallbackFlags) = Self::call);
