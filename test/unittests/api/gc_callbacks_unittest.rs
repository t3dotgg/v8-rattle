// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/gc-callbacks-unittest.cc

use std::ptr;
use crate::include::v8_callbacks::{
    GCCallbackFlags, GCType, GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE, GC_CALLBACK_FLAG_LAST_RESORT, GC_TYPE_ALL,
    NO_GC_CALLBACK_FLAGS,
};
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::{Object, READ_ONLY};
use crate::include::v8_primitive::{Integer, String};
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
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq};
use crate::src::common::globals::GarbageCollectionReason;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::objects::casting::cast;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::PropertyNormalizationMode;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_gc_callbacks_test, get_type_id_test_with_heap_internals_and_context,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true_3, expect_eq, expect_eq_2, expect_gt,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::expect_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTest {
    pub base: TestWithHeapInternalsAndContext,
    pub gc_callbacks_isolate: Ptr<Isolate>,
    pub prologue_call_count: i32,
    pub epilogue_call_count: i32,
    pub prologue_call_count_second: i32,
    pub epilogue_call_count_second: i32,
    pub prologue_call_count_alloc: i32,
    pub epilogue_call_count_alloc: i32,
}

rt::derives!(GCCallbacksTest, base: TestWithHeapInternalsAndContext);

impl GCCallbacksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_CALLBACKS_TEST_VTABLE));
        self.m().gc_callbacks_isolate = Ptr::null();
        self.m().prologue_call_count = 0;
        self.m().epilogue_call_count = 0;
        self.m().prologue_call_count_second = 0;
        self.m().epilogue_call_count_second = 0;
        self.m().prologue_call_count_alloc = 0;
        self.m().epilogue_call_count_alloc = 0;
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }

    #[inline]
    pub unsafe fn prologue_callback_alloc(isolate: Ptr<Isolate>, p2: GCType, flags: GCCallbackFlags) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        check_eq!(flags, NO_GC_CALLBACK_FLAGS, c"flags == v8::kNoGCCallbackFlags");
        check_eq!(
            (*CURRENT_TEST.p()).gc_callbacks_isolate,
            isolate,
            c"current_test_->gc_callbacks_isolate_ == isolate"
        );
        let p = (*CURRENT_TEST.p()).prologue_call_count_alloc.p();
        *p.m() = (*p).wrapping_add(1);
        if !FlagValues::SINGLE_GENERATION.to_value() {
            // Simulate full heap to see if we will reenter this callback
            TestWithHeapInternals::simulate_full_space_new_space(
                &*(*CURRENT_TEST.p()),
                TestWithHeapInternals::heap(&*(*CURRENT_TEST.p())).new_space(),
                Ptr::null(),
            );
        }
        let obj = Object::make(isolate);
        check!(!obj.base.is_empty(), c"!obj.IsEmpty()");
        TestWithHeapInternals::invoke_atomic_major_gc(&*(*CURRENT_TEST.p()));
    }

    pub unsafe fn prologue_callback_alloc_plain(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags) {
        Self::prologue_callback_alloc(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn epilogue_callback_alloc(isolate: Ptr<Isolate>, p2: GCType, flags: GCCallbackFlags) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        check_eq!(flags, NO_GC_CALLBACK_FLAGS, c"flags == v8::kNoGCCallbackFlags");
        check_eq!(
            (*CURRENT_TEST.p()).gc_callbacks_isolate,
            isolate,
            c"current_test_->gc_callbacks_isolate_ == isolate"
        );
        let p = (*CURRENT_TEST.p()).epilogue_call_count_alloc.p();
        *p.m() = (*p).wrapping_add(1);
        if !FlagValues::SINGLE_GENERATION.to_value() {
            // Simulate full heap to see if we will reenter this callback
            TestWithHeapInternals::simulate_full_space_new_space(
                &*(*CURRENT_TEST.p()),
                TestWithHeapInternals::heap(&*(*CURRENT_TEST.p())).new_space(),
                Ptr::null(),
            );
        }
        let obj = Object::make(isolate);
        check!(!obj.base.is_empty(), c"!obj.IsEmpty()");
        TestWithHeapInternals::invoke_atomic_major_gc(&*(*CURRENT_TEST.p()));
    }

    pub unsafe fn epilogue_callback_alloc_plain(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags) {
        Self::epilogue_callback_alloc(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn prologue_callback(isolate: Ptr<Isolate>, p2: GCType, flags: GCCallbackFlags) {
        check_eq!(flags, NO_GC_CALLBACK_FLAGS, c"flags == v8::kNoGCCallbackFlags");
        check_eq!(
            (*CURRENT_TEST.p()).gc_callbacks_isolate,
            isolate,
            c"current_test_->gc_callbacks_isolate_ == isolate"
        );
        let p = (*CURRENT_TEST.p()).prologue_call_count.p();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn prologue_callback_plain(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags) {
        Self::prologue_callback(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn epilogue_callback(isolate: Ptr<Isolate>, p2: GCType, flags: GCCallbackFlags) {
        check_eq!(flags, NO_GC_CALLBACK_FLAGS, c"flags == v8::kNoGCCallbackFlags");
        check_eq!(
            (*CURRENT_TEST.p()).gc_callbacks_isolate,
            isolate,
            c"current_test_->gc_callbacks_isolate_ == isolate"
        );
        let p = (*CURRENT_TEST.p()).epilogue_call_count.p();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn epilogue_callback_plain(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags) {
        Self::epilogue_callback(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn prologue_callback_second(isolate: Ptr<Isolate>, p2: GCType, flags: GCCallbackFlags) {
        check_eq!(flags, NO_GC_CALLBACK_FLAGS, c"flags == v8::kNoGCCallbackFlags");
        check_eq!(
            (*CURRENT_TEST.p()).gc_callbacks_isolate,
            isolate,
            c"current_test_->gc_callbacks_isolate_ == isolate"
        );
        let p = (*CURRENT_TEST.p()).prologue_call_count_second.p();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn prologue_callback_second_plain(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags) {
        Self::prologue_callback_second(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn epilogue_callback_second(isolate: Ptr<Isolate>, p2: GCType, flags: GCCallbackFlags) {
        check_eq!(flags, NO_GC_CALLBACK_FLAGS, c"flags == v8::kNoGCCallbackFlags");
        check_eq!(
            (*CURRENT_TEST.p()).gc_callbacks_isolate,
            isolate,
            c"current_test_->gc_callbacks_isolate_ == isolate"
        );
        let p = (*CURRENT_TEST.p()).epilogue_call_count_second.p();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn epilogue_callback_second_plain(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags) {
        Self::epilogue_callback_second(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn set_up(&self) {
        Test::set_up(self);
        rt::dcheck!((*CURRENT_TEST.p()).is_null());
        *CURRENT_TEST.p().m() = self.p();
    }

    #[inline]
    pub unsafe fn tear_down(&self) {
        rt::dcheck!(!(*CURRENT_TEST.p()).is_null());
        *CURRENT_TEST.p().m() = Ptr::null();
        Test::tear_down(self);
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
    type_info: ptr::null(),
    slots: GCCallbacksTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { (*p0).set_up() },
        tear_down: |p0| unsafe { (*p0).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static CURRENT_TEST: rt::Global<Ptr<GCCallbacksTest>> = rt::Global::new(Ptr::null());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestGCCallbacksTest {
    pub base: GCCallbacksTest,
}

rt::derives!(GCCallbacksTestGCCallbacksTest, base: GCCallbacksTest);

impl GCCallbacksTestGCCallbacksTest {
    pub unsafe fn test_body(&self) {
        // For simulate_full_space in prologue_callback_alloc and epilogue_callback_alloc.
        V8_FLAGS.stress_concurrent_allocation.set(false);
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .cast::<Isolate>();
        self.m().gc_callbacks_isolate = isolate;
        isolate.add_gc_prologue_callback(Some(GCCallbacksTest::prologue_callback_plain), GC_TYPE_ALL);
        isolate.add_gc_epilogue_callback(Some(GCCallbacksTest::epilogue_callback_plain), GC_TYPE_ALL);
        check_eq!(0, self.prologue_call_count, c"0 == prologue_call_count_");
        check_eq!(0, self.epilogue_call_count, c"0 == epilogue_call_count_");
        TestWithHeapInternals::invoke_major_gc(self);
        check_eq!(1, self.prologue_call_count, c"1 == prologue_call_count_");
        check_eq!(1, self.epilogue_call_count, c"1 == epilogue_call_count_");
        isolate.add_gc_prologue_callback(Some(GCCallbacksTest::prologue_callback_second_plain), GC_TYPE_ALL);
        isolate.add_gc_epilogue_callback(Some(GCCallbacksTest::epilogue_callback_second_plain), GC_TYPE_ALL);
        TestWithHeapInternals::invoke_major_gc(self);
        check_eq!(2, self.prologue_call_count, c"2 == prologue_call_count_");
        check_eq!(2, self.epilogue_call_count, c"2 == epilogue_call_count_");
        check_eq!(1, self.prologue_call_count_second, c"1 == prologue_call_count_second_");
        check_eq!(1, self.epilogue_call_count_second, c"1 == epilogue_call_count_second_");
        isolate.remove_gc_prologue_callback(Some(GCCallbacksTest::prologue_callback_plain));
        isolate.remove_gc_epilogue_callback(Some(GCCallbacksTest::epilogue_callback_plain));
        TestWithHeapInternals::invoke_major_gc(self);
        check_eq!(2, self.prologue_call_count, c"2 == prologue_call_count_");
        check_eq!(2, self.epilogue_call_count, c"2 == epilogue_call_count_");
        check_eq!(2, self.prologue_call_count_second, c"2 == prologue_call_count_second_");
        check_eq!(2, self.epilogue_call_count_second, c"2 == epilogue_call_count_second_");
        isolate.remove_gc_prologue_callback(Some(GCCallbacksTest::prologue_callback_second_plain));
        isolate.remove_gc_epilogue_callback(Some(GCCallbacksTest::epilogue_callback_second_plain));
        TestWithHeapInternals::invoke_major_gc(self);
        check_eq!(2, self.prologue_call_count, c"2 == prologue_call_count_");
        check_eq!(2, self.epilogue_call_count, c"2 == epilogue_call_count_");
        check_eq!(2, self.prologue_call_count_second, c"2 == prologue_call_count_second_");
        check_eq!(2, self.epilogue_call_count_second, c"2 == epilogue_call_count_second_");
        check_eq!(0, self.prologue_call_count_alloc, c"0 == prologue_call_count_alloc_");
        check_eq!(0, self.epilogue_call_count_alloc, c"0 == epilogue_call_count_alloc_");
        isolate.add_gc_prologue_callback(Some(GCCallbacksTest::prologue_callback_alloc_plain), GC_TYPE_ALL);
        isolate.add_gc_epilogue_callback(Some(GCCallbacksTest::epilogue_callback_alloc_plain), GC_TYPE_ALL);
        TestWithHeapInternals::invoke_atomic_major_gc(self);
        check_eq!(1, self.prologue_call_count_alloc, c"1 == prologue_call_count_alloc_");
        check_eq!(1, self.epilogue_call_count_alloc, c"1 == epilogue_call_count_alloc_");
        isolate.remove_gc_prologue_callback(Some(GCCallbacksTest::prologue_callback_alloc_plain));
        isolate.remove_gc_epilogue_callback(Some(GCCallbacksTest::epilogue_callback_alloc_plain));
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCCallbacksTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GCCallbacks".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    121,
                ))
                .0,
            ),
            get_type_id_gc_callbacks_test(),
            SuiteApiResolver::<GCCallbacksTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                121,
            ),
            SuiteApiResolver::<GCCallbacksTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                121,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCCallbacksTestGCCallbacksTest>(
                    TestFactoryImpl::<GCCallbacksTestGCCallbacksTest>::new_gc_callbacks_test_gc_callbacks_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCCallbacksTestGCCallbacksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCCallbacksTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_CALLBACKS_TEST_GC_CALLBACKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCCallbacksTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GCCallbacksTestGCCallbacksTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GCCallbacksTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GCCallbacksTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestDisallowJSObjectModificationTest {
    pub base: GCCallbacksTest,
}

rt::derives!(GCCallbacksTestDisallowJSObjectModificationTest, base: GCCallbacksTest);

impl GCCallbacksTestDisallowJSObjectModificationTest {
    pub unsafe fn test_body(&self) {
        // `v8_unittests` runs death tests in "threadsafe" mode, which re-spawns the
        // process and re-runs the test from `main()` for every
        // `EXPECT_DEATH_IF_SUPPORTED` check. Ensure `i::v8_flags.hard_abort = true`
        // so each expected `CHECK` failure terminates immediately without `abort()` /
        // core-dump overhead.
        V8_FLAGS.hard_abort.set(true);
        let isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut context = isolate.get_current_context();
        let mut existing_key = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::new_string(self, c"existing".p());
        let mut new_key = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::new_string(self, c"new_prop".p());
        let mut value = Local::<Value>::from_local_integer(Integer::make(isolate, 42));
        let mut fast_obj = Object::make(isolate);
        check!(
            Ptr::to(&mut fast_obj.create_data_property(context, Local::from_local(existing_key), value))
                .from_just_move(),
            c"fast_obj->CreateDataProperty(context, existing_key, value).FromJust()"
        );
        check!(
            Utils::open_direct_handle_object(fast_obj.deref()).has_fast_properties(),
            c"Utils::OpenDirectHandle(*fast_obj)->HasFastProperties()"
        );
        let mut dict_obj = Object::make(isolate);
        check!(
            Ptr::to(&mut dict_obj.create_data_property(context, Local::from_local(existing_key), value))
                .from_just_move(),
            c"dict_obj->CreateDataProperty(context, existing_key, value).FromJust()"
        );
        JSObject::normalize_properties(WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self), cast::<JSObject, JSReceiver, _, _>(Utils::open_direct_handle_object(dict_obj.deref())), PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES, 0, c"test".p());
        check!(
            !Utils::open_direct_handle_object(dict_obj.deref()).has_fast_properties(),
            c"!Utils::OpenDirectHandle(*dict_obj)->HasFastProperties()"
        );
        let mut prologue_count: usize = 0;
        let mut epilogue_count: usize = 0;
        rt::object!(
            function_7<*mut Isolate, GCType>,
            on_prologue = <function_7<*mut Isolate, GCType>>::construct::<
                GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
            >(GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure {
                fast_obj: fast_obj.p(),
                context: context.p(),
                new_key: new_key.p(),
                value: value.p(),
                existing_key: existing_key.p(),
                dict_obj: dict_obj.p(),
                prologue_count: prologue_count.p()
            })
        );
        rt::object!(
            function_7<*mut Isolate, GCType>,
            on_epilogue = <function_7<*mut Isolate, GCType>>::construct::<
                GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
            >(GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2 {
                fast_obj: fast_obj.p(),
                context: context.p(),
                new_key: new_key.p(),
                value: value.p(),
                epilogue_count: epilogue_count.p()
            })
        );
        let callback_thunk = GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_3 { _empty: 0 };
        isolate.add_gc_prologue_callback_void(callback_thunk.to_fn(), on_prologue.cast(), GC_TYPE_ALL);
        isolate.add_gc_epilogue_callback_void(callback_thunk.to_fn(), on_epilogue.cast(), GC_TYPE_ALL);
        TestWithHeapInternals::invoke_major_gc(self);
        isolate.remove_gc_prologue_callback_with_data(callback_thunk.to_fn(), on_prologue.cast());
        isolate.remove_gc_epilogue_callback_with_data(callback_thunk.to_fn(), on_epilogue.cast());
        expect_eq!(
            Ptr::to(&mut 1),
            prologue_count.p(),
            u32,
            usize,
            c"1u",
            c"prologue_count",
            c"../../test/unittests/api/gc-callbacks-unittest.cc",
            251
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            epilogue_count.p(),
            u32,
            usize,
            c"1u",
            c"epilogue_count",
            c"../../test/unittests/api/gc-callbacks-unittest.cc",
            252
        );
    }
}

pub static GC_CALLBACKS_TEST_DISALLOW_JS_OBJECT_MODIFICATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_callbacks_test_disallow_js_object_modification_test_test_info() {
    *GC_CALLBACKS_TEST_DISALLOW_JS_OBJECT_MODIFICATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCCallbacksTest".p(), rt::zeroed!(allocator<i8>))).0), c"DisallowJSObjectModification".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/gc-callbacks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 166)).0), get_type_id_gc_callbacks_test(), SuiteApiResolver::<GCCallbacksTest>::get_set_up_case_or_suite(c"../../test/unittests/api/gc-callbacks-unittest.cc".p(), 166), SuiteApiResolver::<GCCallbacksTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/gc-callbacks-unittest.cc".p(), 166), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCCallbacksTestDisallowJSObjectModificationTest>(TestFactoryImpl::<GCCallbacksTestDisallowJSObjectModificationTest>::new_gc_callbacks_test_disallow_js_object_modification_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure {
    pub fast_obj: Ptr<Local<Object>>,
    pub context: Ptr<Local<Context>>,
    pub new_key: Ptr<Local<String>>,
    pub value: Ptr<Local<Value>>,
    pub existing_key: Ptr<Local<String>>,
    pub dict_obj: Ptr<Local<Object>>,
    pub prologue_count: Ptr<usize>,
}

impl GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<Isolate>, p2: GCType, p3: GCCallbackFlags) {
        let mut jump: i32 = 0;
        // Adding a new property to a fast-mode JSObject.
        expect_death_if_supported!(
            self.fast_obj.create_data_property(*self.context, Local::from_local(*self.new_key), *self.value).check(),
            c"Check failed: AllowJSObjectModification::IsAllowed".p(),
            jump,
            c"fast_obj->CreateDataProperty(context, new_key, value).Check()",
            c"../../test/unittests/api/gc-callbacks-unittest.cc",
            208
        );
        // Adding an indexed element to a fast-mode JSObject.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(
                        MatcherString,
                        t = make_death_test_matcher(c"Check failed: AllowJSObjectModification::IsAllowed".p())
                    );
                    !DeathTest::create(
                        c"fast_obj->CreateDataProperty(context, 0, value).Check()".p(),
                        t,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                        212,
                        gtest_dt.p(),
                    )
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                self.fast_obj.create_data_property_u32(*self.context, 0, *self.value).check();
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                        212,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
        // Reconfiguring an existing property on a fast-mode JSObject.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(
                        MatcherString,
                        t = make_death_test_matcher(c"Check failed: AllowJSObjectModification::IsAllowed".p())
                    );
                    !DeathTest::create(
                        c"fast_obj->DefineOwnProperty(context, existing_key, value, v8::ReadOnly) .Check()".p(),
                        t,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                        217,
                        gtest_dt.p(),
                    )
                } {
                    jump = 3;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 3;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                self.fast_obj
                                    .define_own_property(
                                        *self.context,
                                        Local::from_local(*self.existing_key),
                                        *self.value,
                                        READ_ONLY,
                                    )
                                    .check();
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                        217,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
        // Deleting a property from a fast-mode JSObject.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(
                        MatcherString,
                        t = make_death_test_matcher(c"Check failed: AllowJSObjectModification::IsAllowed".p())
                    );
                    !DeathTest::create(
                        c"fast_obj->Delete(context, existing_key).Check()".p(),
                        t,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                        220,
                        gtest_dt.p(),
                    )
                } {
                    jump = 4;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 4;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                self.fast_obj.delete(*self.context, Local::from_local(*self.existing_key)).check();
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                        220,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
        // Adding a property to a dictionary-mode JSObject.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(
                        MatcherString,
                        t = make_death_test_matcher(c"Check failed: AllowJSObjectModification::IsAllowed".p())
                    );
                    !DeathTest::create(
                        c"dict_obj->CreateDataProperty(context, new_key, value).Check()".p(),
                        t,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                        224,
                        gtest_dt.p(),
                    )
                } {
                    jump = 5;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 5;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                self.dict_obj
                                    .create_data_property(*self.context, Local::from_local(*self.new_key), *self.value)
                                    .check();
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                        224,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
        // Deleting a property from a dictionary-mode JSObject.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(
                        MatcherString,
                        t = make_death_test_matcher(c"Check failed: AllowJSObjectModification::IsAllowed".p())
                    );
                    !DeathTest::create(
                        c"dict_obj->Delete(context, existing_key).Check()".p(),
                        t,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                        227,
                        gtest_dt.p(),
                    )
                } {
                    jump = 6;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 6;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                self.dict_obj.delete(*self.context, Local::from_local(*self.existing_key)).check();
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/gc-callbacks-unittest.cc".p(),
                        227,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
        *self.prologue_count.m() = (*self.prologue_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2 {
    pub fast_obj: Ptr<Local<Object>>,
    pub context: Ptr<Local<Context>>,
    pub new_key: Ptr<Local<String>>,
    pub value: Ptr<Local<Value>>,
    pub epilogue_count: Ptr<usize>,
}

impl GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<Isolate>, p2: GCType, p3: GCCallbackFlags) {
        let mut jump: i32 = 0;
        // Run a single representative check in epilogue to avoid spawning 6 more
        // "threadsafe" death-test subprocesses.
        expect_death_if_supported!(
            self.fast_obj.create_data_property(*self.context, Local::from_local(*self.new_key), *self.value).check(),
            c"Check failed: AllowJSObjectModification::IsAllowed".p(),
            jump,
            c"fast_obj->CreateDataProperty(context, new_key, value).Check()",
            c"../../test/unittests/api/gc-callbacks-unittest.cc",
            235
        );
        *self.epilogue_count.m() = (*self.epilogue_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_3 {
    pub _empty: u8,
}

impl GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn __invoke(isolate: Ptr<Isolate>, type_: GCType, flags: GCCallbackFlags, data: Ptr<rt::c_void>) {
        rt::zeroed!(Self).call(isolate, type_, flags, data);
    }

    pub unsafe fn __invoke_plain(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags, p3: *mut rt::c_void) {
        Self::__invoke(Ptr::new(p0), p1, p2, Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(&self, isolate: Ptr<Isolate>, type_: GCType, flags: GCCallbackFlags, data: Ptr<rt::c_void>) {
        let fn_ = data.cast::<function_7<*mut Isolate, GCType>>();
        fn_.call(isolate, type_, flags);
    }
}

impl GCCallbacksTestDisallowJSObjectModificationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCCallbacksTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_CALLBACKS_TEST_DISALLOW_JS_OBJECT_MODIFICATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCCallbacksTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GCCallbacksTestDisallowJSObjectModificationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut GCCallbacksTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut GCCallbacksTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallbackScope {
    pub isolate: Ptr<Isolate>,
    pub prologue: function_7<*mut Isolate, GCType>,
    pub epilogue: function_7<*mut Isolate, GCType>,
}

impl CallbackScope {
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        prologue: Ptr<function_7<*mut Isolate, GCType>>,
        epilogue: Ptr<function_7<*mut Isolate, GCType>>,
    ) {
        self.m().isolate = isolate;
        self.m().prologue = function_7::new_copy(prologue);
        self.m().epilogue = function_7::new_copy(epilogue);
        self.isolate.add_gc_prologue_callback_void(Some(Self::prologue_callback_plain), self.p().cast(), GC_TYPE_ALL);
        self.isolate.add_gc_epilogue_callback_void(Some(Self::epilogue_callback_plain), self.p().cast(), GC_TYPE_ALL);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate.remove_gc_prologue_callback_with_data(Some(Self::prologue_callback_plain), self.p().cast());
        self.isolate.remove_gc_epilogue_callback_with_data(Some(Self::epilogue_callback_plain), self.p().cast());
        self.epilogue.destroy();
        self.prologue.destroy();
    }

    #[inline]
    pub unsafe fn prologue_callback(
        isolate: Ptr<Isolate>,
        gc_type: GCType,
        flags: GCCallbackFlags,
        data: Ptr<rt::c_void>,
    ) {
        data.cast::<Self>().prologue.call(isolate, gc_type, flags);
    }

    pub unsafe fn prologue_callback_plain(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags, p3: *mut rt::c_void) {
        Self::prologue_callback(Ptr::new(p0), p1, p2, Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn epilogue_callback(
        isolate: Ptr<Isolate>,
        gc_type: GCType,
        flags: GCCallbackFlags,
        data: Ptr<rt::c_void>,
    ) {
        data.cast::<Self>().epilogue.call(isolate, gc_type, flags);
    }

    pub unsafe fn epilogue_callback_plain(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags, p3: *mut rt::c_void) {
        Self::epilogue_callback(Ptr::new(p0), p1, p2, Ptr::new(p3))
    }
}

impl rt::Destroy for CallbackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallbackScope) { CallbackScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbackFlagsTestCollectAllAvailableGarbageTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(GCCallbackFlagsTestCollectAllAvailableGarbageTest, base: TestWithHeapInternalsAndContext);

impl GCCallbackFlagsTestCollectAllAvailableGarbageTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let mut prologue_count: usize = 0;
        let mut epilogue_count: usize = 0;
        rt::object!(
            callback_scope = CallbackScope::construct(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                Ptr::to(
                    &mut rt::scoped::<function_7<*mut Isolate, GCType>>(rt::function!({
                        let prologue_count = prologue_count.p();
                        move |isolate: Ptr<Isolate>, _: GCType, flags: GCCallbackFlags| {
                            assert_true_3!(
                                (flags & GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE) as i32,
                                c"../../test/unittests/api/gc-callbacks-unittest.cc",
                                c"flags & GCCallbackFlags::kGCCallbackFlagCollectAllAvailableGarbage",
                                304
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_i32(
                                            (flags & GC_CALLBACK_FLAG_LAST_RESORT) as i32
                                        ),
                                        expected_result: false
                                    }
                                );
                                if !gtest_are_.to_bool() {
                                    {
                                        rt::object!(t = Message::construct());
                                        let a = string_view::of(c"../../test/unittests/api/gc-callbacks-unittest.cc");
                                        rt::object!(
                                            string,
                                            t_2 = get_bool_assertion_failure_message(
                                                gtest_are_.assertion_result.p(),
                                                c"flags & GCCallbackFlags::kGCCallbackFlagLastResort".p(),
                                                c"true".p(),
                                                c"false".p()
                                            )
                                        );
                                        rt::object!(
                                            t_3 = AssertHelper::construct_string_view(
                                                TestPartResultType::FatalFailure,
                                                a,
                                                305,
                                                t_2.to_basic_string_view()
                                            )
                                        );
                                        t_3.assign(t);
                                    }
                                    return;
                                }
                            }
                            *prologue_count.m() = (*prologue_count).wrapping_add(1);
                        }
                    }))
                    .0
                ),
                Ptr::to(
                    &mut rt::scoped::<function_7<*mut Isolate, GCType>>(rt::function!({
                        let epilogue_count = epilogue_count.p();
                        move |isolate: Ptr<Isolate>, _: GCType, flags: GCCallbackFlags| {
                            assert_true_3!(
                                (flags & GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE) as i32,
                                c"../../test/unittests/api/gc-callbacks-unittest.cc",
                                c"flags & GCCallbackFlags::kGCCallbackFlagCollectAllAvailableGarbage",
                                310
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_i32(
                                            (flags & GC_CALLBACK_FLAG_LAST_RESORT) as i32
                                        ),
                                        expected_result: false
                                    }
                                );
                                if !gtest_are_.to_bool() {
                                    {
                                        rt::object!(t = Message::construct());
                                        let a = string_view::of(c"../../test/unittests/api/gc-callbacks-unittest.cc");
                                        rt::object!(
                                            string,
                                            t_2 = get_bool_assertion_failure_message(
                                                gtest_are_.assertion_result.p(),
                                                c"flags & GCCallbackFlags::kGCCallbackFlagLastResort".p(),
                                                c"true".p(),
                                                c"false".p()
                                            )
                                        );
                                        rt::object!(
                                            t_3 = AssertHelper::construct_string_view(
                                                TestPartResultType::FatalFailure,
                                                a,
                                                311,
                                                t_2.to_basic_string_view()
                                            )
                                        );
                                        t_3.assign(t);
                                    }
                                    return;
                                }
                            }
                            *epilogue_count.m() = (*epilogue_count).wrapping_add(1);
                        }
                    }))
                    .0
                )
            )
        );
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().collect_all_available_garbage(GarbageCollectionReason::HeapProfiler);
        expect_gt!(
            prologue_count.p(),
            Ptr::to(&mut 0),
            c"prologue_count",
            c"../../test/unittests/api/gc-callbacks-unittest.cc",
            317
        );
        expect_eq_2!(
            prologue_count.p(),
            epilogue_count.p(),
            usize,
            usize,
            c"prologue_count",
            c"epilogue_count",
            c"../../test/unittests/api/gc-callbacks-unittest.cc",
            318
        );
    }
}

pub static GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_callback_flags_test_collect_all_available_garbage_test_test_info() {
    *GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCCallbackFlagsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CollectAllAvailableGarbage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/gc-callbacks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 294)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/api/gc-callbacks-unittest.cc".p(), 294), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/gc-callbacks-unittest.cc".p(), 294), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCCallbackFlagsTestCollectAllAvailableGarbageTest>(TestFactoryImpl::<GCCallbackFlagsTestCollectAllAvailableGarbageTest>::new_gc_callback_flags_test_collect_all_available_garbage_test())).0).release().cast())
    };
}

impl GCCallbackFlagsTestCollectAllAvailableGarbageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: GCCallbackFlagsTestCollectAllAvailableGarbageTestVtable {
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
pub struct GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest, base: TestWithHeapInternalsAndContext);

impl GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let mut prologue_count: usize = 0;
        let mut epilogue_count: usize = 0;
        rt::object!(
            callback_scope = CallbackScope::construct(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                Ptr::to(
                    &mut rt::scoped::<function_7<*mut Isolate, GCType>>(rt::function!({
                        let prologue_count = prologue_count.p();
                        move |isolate: Ptr<Isolate>, _: GCType, flags: GCCallbackFlags| {
                            assert_true_3!(
                                (flags & GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE) as i32,
                                c"../../test/unittests/api/gc-callbacks-unittest.cc",
                                c"flags & GCCallbackFlags::kGCCallbackFlagCollectAllAvailableGarbage",
                                331
                            );
                            assert_true_3!(
                                (flags & GC_CALLBACK_FLAG_LAST_RESORT) as i32,
                                c"../../test/unittests/api/gc-callbacks-unittest.cc",
                                c"flags & GCCallbackFlags::kGCCallbackFlagLastResort",
                                332
                            );
                            *prologue_count.m() = (*prologue_count).wrapping_add(1);
                        }
                    }))
                    .0
                ),
                Ptr::to(
                    &mut rt::scoped::<function_7<*mut Isolate, GCType>>(rt::function!({
                        let epilogue_count = epilogue_count.p();
                        move |isolate: Ptr<Isolate>, _: GCType, flags: GCCallbackFlags| {
                            assert_true_3!(
                                (flags & GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE) as i32,
                                c"../../test/unittests/api/gc-callbacks-unittest.cc",
                                c"flags & GCCallbackFlags::kGCCallbackFlagCollectAllAvailableGarbage",
                                337
                            );
                            assert_true_3!(
                                (flags & GC_CALLBACK_FLAG_LAST_RESORT) as i32,
                                c"../../test/unittests/api/gc-callbacks-unittest.cc",
                                c"flags & GCCallbackFlags::kGCCallbackFlagLastResort",
                                338
                            );
                            *epilogue_count.m() = (*epilogue_count).wrapping_add(1);
                        }
                    }))
                    .0
                )
            )
        );
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().collect_all_available_garbage(GarbageCollectionReason::LastResort);
        expect_gt!(
            prologue_count.p(),
            Ptr::to(&mut 0),
            c"prologue_count",
            c"../../test/unittests/api/gc-callbacks-unittest.cc",
            344
        );
        expect_eq_2!(
            prologue_count.p(),
            epilogue_count.p(),
            usize,
            usize,
            c"prologue_count",
            c"epilogue_count",
            c"../../test/unittests/api/gc-callbacks-unittest.cc",
            345
        );
    }
}

pub static GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_AND_LAST_RESORT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_gc_callback_flags_test_collect_all_available_garbage_and_last_resort_test_test_info() {
    *GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_AND_LAST_RESORT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCCallbackFlagsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CollectAllAvailableGarbageAndLastResort".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/gc-callbacks-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 321)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/api/gc-callbacks-unittest.cc".p(), 321), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/gc-callbacks-unittest.cc".p(), 321), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest>(TestFactoryImpl::<GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest>::new_gc_callback_flags_test_collect_all_available_garbage_and_last_resort_test())).0).release().cast())
    };
}

impl GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_CALLBACK_FLAGS_TEST_COLLECT_ALL_AVAILABLE_GARBAGE_AND_LAST_RESORT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: GCCallbackFlagsTestCollectAllAvailableGarbageAndLastResortTestVtable {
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
