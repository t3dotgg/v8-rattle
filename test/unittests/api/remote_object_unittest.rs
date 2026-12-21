// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/remote-object-unittest.cc

use std::ptr;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_primitive::{Name, NewStringType, String, Utf8Value};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted,
    NamedPropertyHandlerConfiguration, ObjectTemplate, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrRemoteObjectTestCreationContextOfRemoteContextTest,
    UniquePtrRemoteObjectTestCreationContextOfRemoteObjectTest, UniquePtrRemoteObjectTestNormalizeRemoteObjectTest,
    UniquePtrRemoteObjectTestRemoteContextInstanceChecksTest, UniquePtrRemoteObjectTestTypeOfRemoteContextTest,
    UniquePtrRemoteObjectTestTypeOfRemoteObjectTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true_2, expect_streq_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn access_check(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    false
}

pub unsafe fn access_check_plain(p0: usize, p1: usize, p2: usize) -> bool {
    access_check(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    named_getter(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn named_getter(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    Intercepted::No
}

pub unsafe fn constructor(info: Ptr<FunctionCallbackInfo<Value>>) {
    assert_true_2!(
        info.is_construct_call(),
        c"../../test/unittests/api/remote-object-unittest.cc",
        c"info.IsConstructCall()",
        32
    );
}

pub unsafe fn constructor_plain(p0: *const FunctionCallbackInfo<Value>) { constructor(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestCreationContextOfRemoteContextTest {
    pub base: TestWithIsolate,
}

rt::derives!(RemoteObjectTestCreationContextOfRemoteContextTest, base: TestWithIsolate);

impl RemoteObjectTestCreationContextOfRemoteContextTest {
    pub unsafe fn test_body(&self) {
        let global_template = ObjectTemplate::make(self.isolate(), Local::new());
        global_template.set_access_check_callback_and_handler(
            Some(access_check_plain),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Local::new(),
        );
        let remote_context =
            Ptr::to(&mut Context::new_remote_context(self.isolate(), global_template, MaybeLocal::new()))
                .to_local_checked();
        expect_true_2!(
            remote_context.get_creation_context_with_isolate(self.isolate()).is_empty(),
            c"../../test/unittests/api/remote-object-unittest.cc",
            c"remote_context->GetCreationContext(isolate()).IsEmpty()",
            45
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RemoteObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"CreationContextOfRemoteContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/remote-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 37)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".p(), 37), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".p(), 37), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRemoteObjectTestCreationContextOfRemoteContextTest>(TestFactoryImpl::<RemoteObjectTestCreationContextOfRemoteContextTest>::new_remote_object_test_creation_context_of_remote_context_test())).0).release().cast())
    };
}

impl RemoteObjectTestCreationContextOfRemoteContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REMOTE_OBJECT_TEST_CREATION_CONTEXT_OF_REMOTE_CONTEXT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestCreationContextOfRemoteContextTestVtable {
    pub destroy: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteContextTest),
    pub delete: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteContextTest),
    pub set_up: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteContextTest),
    pub tear_down: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteContextTest),
    pub test_body: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteContextTest),
    pub setup: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REMOTE_OBJECT_TEST_CREATION_CONTEXT_OF_REMOTE_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTestCreationContextOfRemoteContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RemoteObjectTestCreationContextOfRemoteContextTestVtable {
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
pub struct RemoteObjectTestCreationContextOfRemoteObjectTest {
    pub base: TestWithIsolate,
}

rt::derives!(RemoteObjectTestCreationContextOfRemoteObjectTest, base: TestWithIsolate);

impl RemoteObjectTestCreationContextOfRemoteObjectTest {
    pub unsafe fn test_body(&self) {
        let constructor_template = FunctionTemplate::make(
            self.isolate(),
            Some(constructor_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        constructor_template.instance_template().set_access_check_callback_and_handler(
            Some(access_check_plain),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Local::new(),
        );
        let remote_object = Ptr::to(&mut constructor_template.new_remote_instance()).to_local_checked();
        expect_true_2!(
            remote_object.get_creation_context_with_isolate(self.isolate()).is_empty(),
            c"../../test/unittests/api/remote-object-unittest.cc",
            c"remote_object->GetCreationContext(isolate()).IsEmpty()",
            57
        );
    }
}

pub static REMOTE_OBJECT_TEST_CREATION_CONTEXT_OF_REMOTE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_remote_object_test_creation_context_of_remote_object_test_test_info() {
    *REMOTE_OBJECT_TEST_CREATION_CONTEXT_OF_REMOTE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RemoteObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"CreationContextOfRemoteObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/remote-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 48)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".p(), 48), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".p(), 48), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRemoteObjectTestCreationContextOfRemoteObjectTest>(TestFactoryImpl::<RemoteObjectTestCreationContextOfRemoteObjectTest>::new_remote_object_test_creation_context_of_remote_object_test())).0).release().cast())
    };
}

impl RemoteObjectTestCreationContextOfRemoteObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REMOTE_OBJECT_TEST_CREATION_CONTEXT_OF_REMOTE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestCreationContextOfRemoteObjectTestVtable {
    pub destroy: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteObjectTest),
    pub delete: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteObjectTest),
    pub set_up: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteObjectTest),
    pub tear_down: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteObjectTest),
    pub test_body: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteObjectTest),
    pub setup: unsafe fn(*mut RemoteObjectTestCreationContextOfRemoteObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REMOTE_OBJECT_TEST_CREATION_CONTEXT_OF_REMOTE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTestCreationContextOfRemoteObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RemoteObjectTestCreationContextOfRemoteObjectTestVtable {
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
pub struct RemoteObjectTestRemoteContextInstanceChecksTest {
    pub base: TestWithIsolate,
}

rt::derives!(RemoteObjectTestRemoteContextInstanceChecksTest, base: TestWithIsolate);

impl RemoteObjectTestRemoteContextInstanceChecksTest {
    pub unsafe fn test_body(&self) {
        let parent_template = FunctionTemplate::make(
            self.isolate(),
            Some(constructor_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let constructor_template = FunctionTemplate::make(
            self.isolate(),
            Some(constructor_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        constructor_template.instance_template().set_access_check_callback_and_handler(
            Some(access_check_plain),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Local::new(),
        );
        constructor_template.inherit(parent_template);
        let remote_context = Ptr::to(&mut Context::new_remote_context(
            self.isolate(),
            constructor_template.instance_template(),
            MaybeLocal::new(),
        ))
        .to_local_checked();
        expect_true!(
            parent_template.has_instance(Local::from_local_object(remote_context)),
            c"../../test/unittests/api/remote-object-unittest.cc",
            c"parent_template->HasInstance(remote_context)",
            75
        );
        expect_true_2!(
            constructor_template.has_instance(Local::from_local_object(remote_context)),
            c"../../test/unittests/api/remote-object-unittest.cc",
            c"constructor_template->HasInstance(remote_context)",
            76
        );
    }
}

pub static REMOTE_OBJECT_TEST_REMOTE_CONTEXT_INSTANCE_CHECKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_remote_object_test_remote_context_instance_checks_test_test_info() {
    *REMOTE_OBJECT_TEST_REMOTE_CONTEXT_INSTANCE_CHECKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RemoteObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemoteContextInstanceChecks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/remote-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 60)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".p(), 60), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".p(), 60), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRemoteObjectTestRemoteContextInstanceChecksTest>(TestFactoryImpl::<RemoteObjectTestRemoteContextInstanceChecksTest>::new_remote_object_test_remote_context_instance_checks_test())).0).release().cast())
    };
}

impl RemoteObjectTestRemoteContextInstanceChecksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REMOTE_OBJECT_TEST_REMOTE_CONTEXT_INSTANCE_CHECKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestRemoteContextInstanceChecksTestVtable {
    pub destroy: unsafe fn(*mut RemoteObjectTestRemoteContextInstanceChecksTest),
    pub delete: unsafe fn(*mut RemoteObjectTestRemoteContextInstanceChecksTest),
    pub set_up: unsafe fn(*mut RemoteObjectTestRemoteContextInstanceChecksTest),
    pub tear_down: unsafe fn(*mut RemoteObjectTestRemoteContextInstanceChecksTest),
    pub test_body: unsafe fn(*mut RemoteObjectTestRemoteContextInstanceChecksTest),
    pub setup: unsafe fn(*mut RemoteObjectTestRemoteContextInstanceChecksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REMOTE_OBJECT_TEST_REMOTE_CONTEXT_INSTANCE_CHECKS_TEST_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTestRemoteContextInstanceChecksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RemoteObjectTestRemoteContextInstanceChecksTestVtable {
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
pub struct RemoteObjectTestTypeOfRemoteContextTest {
    pub base: TestWithIsolate,
}

rt::derives!(RemoteObjectTestTypeOfRemoteContextTest, base: TestWithIsolate);

impl RemoteObjectTestTypeOfRemoteContextTest {
    pub unsafe fn test_body(&self) {
        let global_template = ObjectTemplate::make(self.isolate(), Local::new());
        global_template.set_access_check_callback_and_handler(
            Some(access_check_plain),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Local::new(),
        );
        let remote_context =
            Ptr::to(&mut Context::new_remote_context(self.isolate(), global_template, MaybeLocal::new()))
                .to_local_checked();
        rt::object!(
            result = Utf8Value::construct(self.isolate(), Local::from_local(remote_context.type_of(self.isolate())))
        );
        expect_streq_2!(
            c"object".p(),
            (*result).deref_mut(),
            c"\"object\"",
            c"*result",
            c"../../test/unittests/api/remote-object-unittest.cc",
            88
        );
    }
}

pub static REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_CONTEXT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_remote_object_test_type_of_remote_context_test_test_info() {
    *REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_CONTEXT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RemoteObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"TypeOfRemoteContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/remote-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 79)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".p(), 79), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".p(), 79), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRemoteObjectTestTypeOfRemoteContextTest>(TestFactoryImpl::<RemoteObjectTestTypeOfRemoteContextTest>::new_remote_object_test_type_of_remote_context_test())).0).release().cast())
    };
}

impl RemoteObjectTestTypeOfRemoteContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_CONTEXT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestTypeOfRemoteContextTestVtable {
    pub destroy: unsafe fn(*mut RemoteObjectTestTypeOfRemoteContextTest),
    pub delete: unsafe fn(*mut RemoteObjectTestTypeOfRemoteContextTest),
    pub set_up: unsafe fn(*mut RemoteObjectTestTypeOfRemoteContextTest),
    pub tear_down: unsafe fn(*mut RemoteObjectTestTypeOfRemoteContextTest),
    pub test_body: unsafe fn(*mut RemoteObjectTestTypeOfRemoteContextTest),
    pub setup: unsafe fn(*mut RemoteObjectTestTypeOfRemoteContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTestTypeOfRemoteContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RemoteObjectTestTypeOfRemoteContextTestVtable {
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
pub struct RemoteObjectTestTypeOfRemoteObjectTest {
    pub base: TestWithIsolate,
}

rt::derives!(RemoteObjectTestTypeOfRemoteObjectTest, base: TestWithIsolate);

impl RemoteObjectTestTypeOfRemoteObjectTest {
    pub unsafe fn test_body(&self) {
        let constructor_template = FunctionTemplate::make(
            self.isolate(),
            Some(constructor_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        constructor_template.instance_template().set_access_check_callback_and_handler(
            Some(access_check_plain),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Local::new(),
        );
        let remote_object = Ptr::to(&mut constructor_template.new_remote_instance()).to_local_checked();
        rt::object!(
            result = Utf8Value::construct(self.isolate(), Local::from_local(remote_object.type_of(self.isolate())))
        );
        expect_streq_2!(
            c"object".p(),
            (*result).deref_mut(),
            c"\"object\"",
            c"*result",
            c"../../test/unittests/api/remote-object-unittest.cc",
            101
        );
    }
}

pub static REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_remote_object_test_type_of_remote_object_test_test_info() {
    *REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RemoteObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"TypeOfRemoteObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/remote-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 91)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".p(), 91), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".p(), 91), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRemoteObjectTestTypeOfRemoteObjectTest>(TestFactoryImpl::<RemoteObjectTestTypeOfRemoteObjectTest>::new_remote_object_test_type_of_remote_object_test())).0).release().cast())
    };
}

impl RemoteObjectTestTypeOfRemoteObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestTypeOfRemoteObjectTestVtable {
    pub destroy: unsafe fn(*mut RemoteObjectTestTypeOfRemoteObjectTest),
    pub delete: unsafe fn(*mut RemoteObjectTestTypeOfRemoteObjectTest),
    pub set_up: unsafe fn(*mut RemoteObjectTestTypeOfRemoteObjectTest),
    pub tear_down: unsafe fn(*mut RemoteObjectTestTypeOfRemoteObjectTest),
    pub test_body: unsafe fn(*mut RemoteObjectTestTypeOfRemoteObjectTest),
    pub setup: unsafe fn(*mut RemoteObjectTestTypeOfRemoteObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REMOTE_OBJECT_TEST_TYPE_OF_REMOTE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTestTypeOfRemoteObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RemoteObjectTestTypeOfRemoteObjectTestVtable {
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
pub struct RemoteObjectTestNormalizeRemoteObjectTest {
    pub base: TestWithIsolate,
}

rt::derives!(RemoteObjectTestNormalizeRemoteObjectTest, base: TestWithIsolate);

impl RemoteObjectTestNormalizeRemoteObjectTest {
    pub unsafe fn test_body(&self) {
        let constructor_template = FunctionTemplate::make(
            self.isolate(),
            Some(constructor_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        constructor_template.instance_template().set_access_check_callback_and_handler(
            Some(access_check_plain),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                Some(named_getter_plain),
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Local::new(),
        );
        let remote_object = Ptr::to(&mut constructor_template.new_remote_instance()).to_local_checked();
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        context
            .global()
            .set(
                context,
                Local::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                    self.isolate(),
                    Ptr::new(rt::literal(b"remoteObj\0")),
                    NewStringType::Normal,
                )),
                Local::from_local_object(remote_object),
            )
            .check();
        self.try_run_js(c"const src = {};for (let i = 0; i < 1200; i++) src['p' + i] = 1;try { Object.assign(remoteObj, src); } catch (e) {}".p());
    }
}

pub static REMOTE_OBJECT_TEST_NORMALIZE_REMOTE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_remote_object_test_normalize_remote_object_test_test_info() {
    *REMOTE_OBJECT_TEST_NORMALIZE_REMOTE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RemoteObjectTest".p(), rt::zeroed!(allocator<i8>))).0), c"NormalizeRemoteObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/remote-object-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 104)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".p(), 104), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/remote-object-unittest.cc".p(), 104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRemoteObjectTestNormalizeRemoteObjectTest>(TestFactoryImpl::<RemoteObjectTestNormalizeRemoteObjectTest>::new_remote_object_test_normalize_remote_object_test())).0).release().cast())
    };
}

impl RemoteObjectTestNormalizeRemoteObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REMOTE_OBJECT_TEST_NORMALIZE_REMOTE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectTestNormalizeRemoteObjectTestVtable {
    pub destroy: unsafe fn(*mut RemoteObjectTestNormalizeRemoteObjectTest),
    pub delete: unsafe fn(*mut RemoteObjectTestNormalizeRemoteObjectTest),
    pub set_up: unsafe fn(*mut RemoteObjectTestNormalizeRemoteObjectTest),
    pub tear_down: unsafe fn(*mut RemoteObjectTestNormalizeRemoteObjectTest),
    pub test_body: unsafe fn(*mut RemoteObjectTestNormalizeRemoteObjectTest),
    pub setup: unsafe fn(*mut RemoteObjectTestNormalizeRemoteObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REMOTE_OBJECT_TEST_NORMALIZE_REMOTE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RemoteObjectTestNormalizeRemoteObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RemoteObjectTestNormalizeRemoteObjectTestVtable {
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
