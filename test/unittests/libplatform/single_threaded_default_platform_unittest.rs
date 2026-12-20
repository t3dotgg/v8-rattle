// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/single-threaded-default-platform-unittest.cc

use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_TracingController_f7ec3, make_unique_T_712, unique_ptr_395b,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::flags::flags::{FlagList, FlagValue, v8_flags};
use crate::src::handles::handles::HandleScope;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::NewSingleThreadedDefaultPlatform;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_43c8;
use crate::test_::unittests::heap::heap_utils::InvokeMemoryReducingMajorGCs;
use crate::test_::unittests::test_utils::{WithIsolateMixin, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithSingleThreadedDefaultPlatformMixin_Test {
    pub base: Test,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithSingleThreadedDefaultPlatformMixin_Test_vtable {
    pub destroy: unsafe fn(*mut WithSingleThreadedDefaultPlatformMixin_Test),
    pub delete: unsafe fn(*mut WithSingleThreadedDefaultPlatformMixin_Test),
    pub SetUp: unsafe fn(*mut WithSingleThreadedDefaultPlatformMixin_Test),
    pub TearDown: unsafe fn(*mut WithSingleThreadedDefaultPlatformMixin_Test),
    pub TestBody: unsafe fn(*mut WithSingleThreadedDefaultPlatformMixin_Test),
    pub Setup: unsafe fn(*mut WithSingleThreadedDefaultPlatformMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithSingleThreadedDefaultPlatformMixin_Test_VTABLE: rt::Const<(
    rt::VTable<WithSingleThreadedDefaultPlatformMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithSingleThreadedDefaultPlatformMixin_Test_vtable {
        destroy: WithSingleThreadedDefaultPlatformMixin_Test::dtor,
        delete: |p0| unsafe {
            WithSingleThreadedDefaultPlatformMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithSingleThreadedDefaultPlatformMixin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WithSingleThreadedDefaultPlatformMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_157();
        __Cr_unique_ptr_Platform_41566::op_assign_unique_ptr_Platform_ref(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewSingleThreadedDefaultPlatform(
                idle_task_support::kDisabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        crate::include::v8_initialization::V8::Initialize();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const WithSingleThreadedDefaultPlatformMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        Test::dtor(this as *mut Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleThreadedDefaultPlatformTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleThreadedDefaultPlatformTest_vtable {
    pub destroy: unsafe fn(*mut SingleThreadedDefaultPlatformTest),
    pub delete: unsafe fn(*mut SingleThreadedDefaultPlatformTest),
    pub SetUp: unsafe fn(*mut SingleThreadedDefaultPlatformTest),
    pub TearDown: unsafe fn(*mut SingleThreadedDefaultPlatformTest),
    pub TestBody: unsafe fn(*mut SingleThreadedDefaultPlatformTest),
    pub Setup: unsafe fn(*mut SingleThreadedDefaultPlatformTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SingleThreadedDefaultPlatformTest_VTABLE: rt::Const<
    (rt::VTable<SingleThreadedDefaultPlatformTest_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SingleThreadedDefaultPlatformTest_vtable {
        destroy: SingleThreadedDefaultPlatformTest::dtor,
        delete: |p0| unsafe {
            SingleThreadedDefaultPlatformTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SingleThreadedDefaultPlatformTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>::v8_ctor_970e1(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SingleThreadedDefaultPlatformTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>::v8_dtor_1ab9e(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>,
        );
    }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).single_threaded, true);
        FlagList::EnforceFlagImplications();
    }

    #[inline]
    pub unsafe fn TearDownTestSuite() {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test {
    pub base: SingleThreadedDefaultPlatformTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test_vtable {
    pub destroy: unsafe fn(*mut SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test),
    pub delete: unsafe fn(*mut SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test),
    pub SetUp: unsafe fn(*mut SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test),
    pub TearDown: unsafe fn(*mut SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test),
    pub TestBody: unsafe fn(*mut SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test),
    pub Setup: unsafe fn(
        *mut SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test_VTABLE: rt::Const<(
    rt::VTable<SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test_vtable {
        destroy: SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test::dtor,
        delete: |p0| unsafe {
            SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SingleThreadedDefaultPlatformTest::ctor(this as *mut SingleThreadedDefaultPlatformTest);
        *(this as *mut *const rt::Table) =
            &raw const SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>,
            )));
            let env = Context::New(
                WithIsolateScopeMixin::<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, env);
            let _context_scope = rt::guard(context_scope);
            WithIsolateScopeMixin::<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>,
                c"function f() {  for (let i = 0; i < 10; i++)    (new Array(10)).fill(0);  return 0;}f();".as_ptr(),
            );
        }
        WithIsolateScopeMixin::<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>::InvokeMinorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>,
            WithIsolateScopeMixin::<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>,
            ),
        );
        InvokeMemoryReducingMajorGCs(WithIsolateScopeMixin::<
            WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test>>,
        ));
    }
}

pub static SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test_test_info_() {
    *SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_395b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SingleThreadedDefaultPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleThreadedDefaultPlatform".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/single-threaded-default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            GetTypeId_43c8(),
            SuiteApiResolver::<SingleThreadedDefaultPlatformTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_de66d(
                c"../../test/unittests/libplatform/single-threaded-default-platform-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<SingleThreadedDefaultPlatformTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_dd973(
                c"../../test/unittests/libplatform/single-threaded-default-platform-unittest.cc".as_ptr(),
                52,
            ),
            unique_ptr_395b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test>,
                >(TestFactoryImpl::<
                    SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test,
                >::internal_new_f41df());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SingleThreadedDefaultPlatformTest_SingleThreadedDefaultPlatform_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SingleThreadedDefaultPlatformTest::dtor(this as *mut SingleThreadedDefaultPlatformTest);
    }
}
