// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/runtime/runtime-debug-unittest.cc

use std::ptr;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::WriteFlags;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrRuntimeTestDoesNotReturnPrototypeWhenInacessibleTest, UniquePtrRuntimeTestReturnsPrototypeTest,
    UniquePtrRuntimeTestWasmTableWithoutInstanceTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::tagged::Tagged;
use crate::src::runtime::runtime::Runtime;
use crate::src::wasm::value_type::WASM_ANY_REF;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_objects::WasmTableObject;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_u32_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq_3, assert_false,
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
pub struct RuntimeTestReturnsPrototypeTest {
    pub base: TestWithContext,
}

rt::derives!(RuntimeTestReturnsPrototypeTest, base: TestWithContext);

impl RuntimeTestReturnsPrototypeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let object = Object::make(TestWithIsolate::isolate(self));
        let i_result = <DirectHandle<JSArray>>::from_handle(
            Runtime::get_internal_properties(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_receiver(Utils::open_direct_handle_object(object.deref())),
            )
            .to_handle_checked(),
        );
        let result = Utils::to_local_js_array(i_result);
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_u32_u32(c"result->Length()".p(), c"1u".p(), Ptr::to(&mut result.length()), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(),
                        29,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::local!(name_buffer, [i8; 100]);
        Ptr::to(&mut result.get_u32(self.context(), 0)).to_local_checked().as_string().write_utf8(
            TestWithIsolate::isolate(self),
            name_buffer.cast(),
            rt::len(name_buffer),
            WriteFlags::NULL_TERMINATE as i32,
            Ptr::null(),
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 14], string, ()>(c"\"[[Prototype]]\"".p(), c"std::string(name_buffer)".p(), Ptr::new(rt::literal(b"[[Prototype]]\0")), Ptr::to(&mut rt::scoped(string::with_value(name_buffer.cast(), rt::zeroed!(allocator<i8>))).0)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(),
                    37,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RuntimeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReturnsPrototype".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    20,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(),
                20,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(),
                20,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRuntimeTestReturnsPrototypeTest>(
                    TestFactoryImpl::<RuntimeTestReturnsPrototypeTest>::new_runtime_test_returns_prototype_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RuntimeTestReturnsPrototypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUNTIME_TEST_RETURNS_PROTOTYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTestReturnsPrototypeTestVtable {
    pub destroy: unsafe fn(*mut RuntimeTestReturnsPrototypeTest),
    pub delete: unsafe fn(*mut RuntimeTestReturnsPrototypeTest),
    pub set_up: unsafe fn(*mut RuntimeTestReturnsPrototypeTest),
    pub tear_down: unsafe fn(*mut RuntimeTestReturnsPrototypeTest),
    pub test_body: unsafe fn(*mut RuntimeTestReturnsPrototypeTest),
    pub setup: unsafe fn(*mut RuntimeTestReturnsPrototypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUNTIME_TEST_RETURNS_PROTOTYPE_TEST_VTABLE: rt::Const<(rt::VTable<RuntimeTestReturnsPrototypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RuntimeTestReturnsPrototypeTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest {
    pub base: TestWithContext,
}

rt::derives!(RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest, base: TestWithContext);

impl RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let object_template = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        object_template.set_access_check_callback(Some(access_check_plain), Local::new());
        let object = Ptr::to(&mut object_template.new_instance(self.context())).to_local_checked();
        let i_result = <DirectHandle<JSArray>>::from_handle(
            Runtime::get_internal_properties(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_receiver(Utils::open_direct_handle_object(object.deref())),
            )
            .to_handle_checked(),
        );
        let result = Utils::to_local_js_array(i_result);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"0u".p(), c"result->Length()".p(), Ptr::to(&mut 0), Ptr::to(&mut result.length())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(),
                    58,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static RUNTIME_TEST_DOES_NOT_RETURN_PROTOTYPE_WHEN_INACESSIBLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_runtime_test_does_not_return_prototype_when_inacessible_test_test_info() {
    *RUNTIME_TEST_DOES_NOT_RETURN_PROTOTYPE_WHEN_INACESSIBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RuntimeTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoesNotReturnPrototypeWhenInacessible".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 45)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(), 45), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(), 45), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRuntimeTestDoesNotReturnPrototypeWhenInacessibleTest>(TestFactoryImpl::<RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest>::new_runtime_test_does_not_return_prototype_when_inacessible_test())).0).release().cast())
    };
}

impl RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUNTIME_TEST_DOES_NOT_RETURN_PROTOTYPE_WHEN_INACESSIBLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTestDoesNotReturnPrototypeWhenInacessibleTestVtable {
    pub destroy: unsafe fn(*mut RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest),
    pub delete: unsafe fn(*mut RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest),
    pub set_up: unsafe fn(*mut RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest),
    pub tear_down: unsafe fn(*mut RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest),
    pub test_body: unsafe fn(*mut RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest),
    pub setup:
        unsafe fn(*mut RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUNTIME_TEST_DOES_NOT_RETURN_PROTOTYPE_WHEN_INACESSIBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RuntimeTestDoesNotReturnPrototypeWhenInacessibleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RuntimeTestDoesNotReturnPrototypeWhenInacessibleTestVtable {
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
pub struct RuntimeTestWasmTableWithoutInstanceTest {
    pub base: TestWithContext,
}

rt::derives!(RuntimeTestWasmTableWithoutInstanceTest, base: TestWithContext);

impl RuntimeTestWasmTableWithoutInstanceTest {
    pub unsafe fn test_body(&self) {
        let initial: u32 = 1;
        let has_maximum = false;
        let maximum: u32 = u32::MAX;
        let table = WasmTableObject::make(
            TestWithIsolate::i_isolate(self),
            DirectHandle::new(),
            WASM_ANY_REF.to_value_type(),
            WASM_ANY_REF.to_canonical_value_type(),
            initial,
            has_maximum,
            maximum as usize,
            DirectHandle::from_handle_null(TestWithIsolate::i_isolate(self).factory().null_value()),
            AddressType::I32,
            Ptr::null(),
            MaybeDirectHandle::new(),
        );
        let result = MaybeDirectHandle::from_maybe_handle(Runtime::get_internal_properties(
            TestWithIsolate::i_isolate(self),
            DirectHandle::<objects::Object, Handle<objects::Object>>::from_direct_handle_wasm_table_object(table),
        ));
        assert_false!(
            result.is_null(),
            c"../../test/unittests/runtime/runtime-debug-unittest.cc",
            c"result.is_null()",
            72
        );
        // ["[[Prototype]]", <map>, "[[Entries]]", <entries>]
        assert_eq_3!(
            Ptr::to(&mut 4),
            Ptr::to(&mut result.to_handle_checked().elements().length()).value_move(),
            c"4u",
            c"result.ToHandleChecked()->elements()->length().value()",
            c"../../test/unittests/runtime/runtime-debug-unittest.cc",
            74
        );
        let entries = DirectHandle::<objects::Object, Handle<objects::Object>>::from_handle(
            objects::Object::get_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(result.to_handle_checked()),
                3,
            )
            .to_handle_checked_2(),
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"1u".p(), c"Cast<JSArray>(*entries)->elements()->length().value()".p(), Ptr::to(&mut 1), Ptr::to(&mut cast::<JSArray, objects::Object, _, Tagged<JSArray>>(entries.deref_object()).elements().length()).value_move()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(),
                    78,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static RUNTIME_TEST_WASM_TABLE_WITHOUT_INSTANCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_runtime_test_wasm_table_without_instance_test_test_info() {
    *RUNTIME_TEST_WASM_TABLE_WITHOUT_INSTANCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RuntimeTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmTableWithoutInstance".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(), 62), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/runtime/runtime-debug-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRuntimeTestWasmTableWithoutInstanceTest>(TestFactoryImpl::<RuntimeTestWasmTableWithoutInstanceTest>::new_runtime_test_wasm_table_without_instance_test())).0).release().cast())
    };
}

impl RuntimeTestWasmTableWithoutInstanceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUNTIME_TEST_WASM_TABLE_WITHOUT_INSTANCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTestWasmTableWithoutInstanceTestVtable {
    pub destroy: unsafe fn(*mut RuntimeTestWasmTableWithoutInstanceTest),
    pub delete: unsafe fn(*mut RuntimeTestWasmTableWithoutInstanceTest),
    pub set_up: unsafe fn(*mut RuntimeTestWasmTableWithoutInstanceTest),
    pub tear_down: unsafe fn(*mut RuntimeTestWasmTableWithoutInstanceTest),
    pub test_body: unsafe fn(*mut RuntimeTestWasmTableWithoutInstanceTest),
    pub setup: unsafe fn(*mut RuntimeTestWasmTableWithoutInstanceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUNTIME_TEST_WASM_TABLE_WITHOUT_INSTANCE_TEST_VTABLE: rt::Const<(
    rt::VTable<RuntimeTestWasmTableWithoutInstanceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RuntimeTestWasmTableWithoutInstanceTestVtable {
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
