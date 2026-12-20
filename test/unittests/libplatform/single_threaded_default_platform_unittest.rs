// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/single-threaded-default-platform-unittest.cc

use crate::include::v8_initialization;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_platform::{Platform, TracingController};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrSingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::check_not_null;
use crate::src::flags::flags::{FlagList, FlagValue, V8_FLAGS};
use crate::src::handles::handles::HandleScope;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::new_single_threaded_default_platform;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_single_threaded_default_platform_test;
use crate::test_::unittests::heap::heap_utils::invoke_memory_reducing_major_gcs;
use crate::test_::unittests::test_utils::{CountersMode, WithIsolateMixin, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithSingleThreadedDefaultPlatformMixin {
    pub base: Test,
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
}

impl WithSingleThreadedDefaultPlatformMixin {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_single_threaded_default_platform(
                IdleTaskSupport::Disabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
            ))
            .0,
        );
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing((*this).platform.get());
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE);
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        Test::destroy(this as *mut Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithSingleThreadedDefaultPlatformMixinVtable {
    pub destroy: unsafe fn(*mut WithSingleThreadedDefaultPlatformMixin),
    pub delete: unsafe fn(*mut WithSingleThreadedDefaultPlatformMixin),
    pub set_up: unsafe fn(*mut WithSingleThreadedDefaultPlatformMixin),
    pub tear_down: unsafe fn(*mut WithSingleThreadedDefaultPlatformMixin),
    pub test_body: unsafe fn(*mut WithSingleThreadedDefaultPlatformMixin),
    pub setup: unsafe fn(*mut WithSingleThreadedDefaultPlatformMixin) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithSingleThreadedDefaultPlatformMixinVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithSingleThreadedDefaultPlatformMixinVtable {
        destroy: WithSingleThreadedDefaultPlatformMixin::destroy,
        delete: |p0| unsafe {
            WithSingleThreadedDefaultPlatformMixin::destroy(p0);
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
pub struct SingleThreadedDefaultPlatformTest {
    pub base: WithIsolateScopeMixin<
        WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
    >,
}

impl SingleThreadedDefaultPlatformTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >::construct_test_with_single_threaded_default_platform_mixin(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >,
        );
        *(this as *mut *const rt::Table) = rt::table!(SINGLE_THREADED_DEFAULT_PLATFORM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >::destroy_test_with_single_threaded_default_platform_mixin(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >,
        );
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).single_threaded, true);
        FlagList::enforce_flag_implications();
    }

    #[inline]
    pub unsafe fn tear_down_test_suite() {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleThreadedDefaultPlatformTestVtable {
    pub destroy: unsafe fn(*mut SingleThreadedDefaultPlatformTest),
    pub delete: unsafe fn(*mut SingleThreadedDefaultPlatformTest),
    pub set_up: unsafe fn(*mut SingleThreadedDefaultPlatformTest),
    pub tear_down: unsafe fn(*mut SingleThreadedDefaultPlatformTest),
    pub test_body: unsafe fn(*mut SingleThreadedDefaultPlatformTest),
    pub setup: unsafe fn(*mut SingleThreadedDefaultPlatformTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SINGLE_THREADED_DEFAULT_PLATFORM_TEST_VTABLE: rt::Const<(
    rt::VTable<SingleThreadedDefaultPlatformTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SingleThreadedDefaultPlatformTestVtable {
        destroy: SingleThreadedDefaultPlatformTest::destroy,
        delete: |p0| unsafe {
            SingleThreadedDefaultPlatformTest::destroy(p0);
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
pub struct SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest {
    pub base: SingleThreadedDefaultPlatformTest,
}

impl SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
                >,
            )));
            let env = Context::make(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
                >::isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(context_scope = ContextScope::construct(env));
            WithIsolateScopeMixin::<
                WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >::run_js(
                this as *mut WithIsolateScopeMixin<
                    WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
                >,
                c"function f() {  for (let i = 0; i < 10; i++)    (new Array(10)).fill(0);  return 0;}f();".as_ptr(),
            );
        }
        WithIsolateScopeMixin::<
            WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >::invoke_minor_gc(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >,
            WithIsolateScopeMixin::<
                WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
                >,
            ),
        );
        invoke_memory_reducing_major_gcs(WithIsolateScopeMixin::<
            WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >,
        ));
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SingleThreadedDefaultPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleThreadedDefaultPlatform".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/single-threaded-default-platform-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 52)).0, get_type_id_single_threaded_default_platform_test(), SuiteApiResolver::<SingleThreadedDefaultPlatformTest>::get_set_up_case_or_suite_single_threaded_default_platform_test(c"../../test/unittests/libplatform/single-threaded-default-platform-unittest.cc".as_ptr(), 52), SuiteApiResolver::<SingleThreadedDefaultPlatformTest>::get_tear_down_case_or_suite_single_threaded_default_platform_test(c"../../test/unittests/libplatform/single-threaded-default-platform-unittest.cc".as_ptr(), 52), UniquePtrSingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest>, UniquePtrSingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest>(TestFactoryImpl::<SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest>::new_single_threaded_default_platform_test_single_threaded_default_platform_test())).0) as *mut TestFactoryBase)
    };
}

impl SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SingleThreadedDefaultPlatformTest::construct(this as *mut SingleThreadedDefaultPlatformTest);
        *(this as *mut *const rt::Table) =
            rt::table!(SINGLE_THREADED_DEFAULT_PLATFORM_TEST_SINGLE_THREADED_DEFAULT_PLATFORM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SingleThreadedDefaultPlatformTest::destroy(this as *mut SingleThreadedDefaultPlatformTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTestVtable {
    pub destroy: unsafe fn(*mut SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest),
    pub delete: unsafe fn(*mut SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest),
    pub set_up: unsafe fn(*mut SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest),
    pub tear_down: unsafe fn(*mut SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest),
    pub test_body: unsafe fn(*mut SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest),
    pub setup: unsafe fn(
        *mut SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SINGLE_THREADED_DEFAULT_PLATFORM_TEST_SINGLE_THREADED_DEFAULT_PLATFORM_TEST_VTABLE: rt::Const<(
    rt::VTable<SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTestVtable {
        destroy: SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest::destroy,
        delete: |p0| unsafe {
            SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
