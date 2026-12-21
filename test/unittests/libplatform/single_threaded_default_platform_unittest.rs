// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/single-threaded-default-platform-unittest.cc

use std::ptr;
use crate::include::v8_initialization;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping};
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_platform::Platform;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::memory::{
    UniquePtrSingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::check_not_null;
use crate::src::flags::flags::{FlagList, V8_FLAGS};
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
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithSingleThreadedDefaultPlatformMixin {
    pub base: Test,
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
}

rt::derives!(WithSingleThreadedDefaultPlatformMixin, base: Test);

impl WithSingleThreadedDefaultPlatformMixin {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE));
        self.m().platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        self.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(new_single_threaded_default_platform(
                IdleTaskSupport::Disabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
            ))
            .0,
        ));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing(self.platform.get());
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        self.platform.destroy::<(), (), (), ()>();
        Test::destroy(self);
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
    type_info: ptr::null(),
    slots: WithSingleThreadedDefaultPlatformMixinVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleThreadedDefaultPlatformTest {
    pub base: WithIsolateScopeMixin<
        WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
    >,
}

rt::derives!(SingleThreadedDefaultPlatformTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl SingleThreadedDefaultPlatformTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >::construct_test_with_single_threaded_default_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SINGLE_THREADED_DEFAULT_PLATFORM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >::destroy_test_with_single_threaded_default_platform_mixin(self);
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.single_threaded.set(true);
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
    type_info: ptr::null(),
    slots: SingleThreadedDefaultPlatformTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest {
    pub base: SingleThreadedDefaultPlatformTest,
}

rt::derives!(SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest, base: SingleThreadedDefaultPlatformTest);

impl SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest {
    pub unsafe fn test_body(&self) {
        {
            let _scope = rt::scoped(HandleScope::new(self.i_isolate()));
            let env = Context::make(
                self.isolate(),
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(env));
            self.run_js(
                c"function f() {  for (let i = 0; i < 10; i++)    (new Array(10)).fill(0);  return 0;}f();".p(),
            );
        }
        self.invoke_minor_gc(self.i_isolate());
        invoke_memory_reducing_major_gcs(self.i_isolate());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SingleThreadedDefaultPlatformTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleThreadedDefaultPlatform".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/single-threaded-default-platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 52)).0), get_type_id_single_threaded_default_platform_test(), SuiteApiResolver::<SingleThreadedDefaultPlatformTest>::get_set_up_case_or_suite_single_threaded_default_platform_test(c"../../test/unittests/libplatform/single-threaded-default-platform-unittest.cc".p(), 52), SuiteApiResolver::<SingleThreadedDefaultPlatformTest>::get_tear_down_case_or_suite_single_threaded_default_platform_test(c"../../test/unittests/libplatform/single-threaded-default-platform-unittest.cc".p(), 52), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest>(TestFactoryImpl::<SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest>::new_single_threaded_default_platform_test_single_threaded_default_platform_test())).0).release().cast())
    };
}

impl SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SingleThreadedDefaultPlatformTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SINGLE_THREADED_DEFAULT_PLATFORM_TEST_SINGLE_THREADED_DEFAULT_PLATFORM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SingleThreadedDefaultPlatformTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SingleThreadedDefaultPlatformTestSingleThreadedDefaultPlatformTestVtable {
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
