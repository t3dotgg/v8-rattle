// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/runtime/runtime-debug-unittest.cc

use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{String, WriteFlags};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrRuntimeTestDoesNotReturnPrototypeWhenInacessibleTest, UniquePtrRuntimeTestReturnsPrototypeTest,
    UniquePtrRuntimeTestWasmTableWithoutInstanceTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::runtime::runtime::Runtime;
use crate::src::wasm::value_type::WASM_ANY_REF;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_objects::{WasmDispatchTable, WasmTableObject, WasmTrustedInstanceData};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_u32_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTestReturnsPrototypeTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RuntimeTestReturnsPrototypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let object = Object::make(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let i_result = DirectHandle::<JSArray>::from_handle(Runtime::get_internal_properties(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<objects::Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<Object>::deref(&raw const object)))).to_handle_checked());
        let result = Utils::to_local_js_array(i_result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_u32_u32(
                &raw mut gtest_ar,
                c"result->Length()".as_ptr(),
                c"1u".as_ptr(),
                &Array::length(Local::<Array>::arrow(&raw const result)),
                &1,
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
                        c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::local!(name_buffer, [i8; 100]);
        String::write_utf8(
            Local::<String>::arrow(
                &MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                    Local::<Array>::arrow(&raw const result) as *mut Object,
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    0,
                ))
                .as_string(),
            ),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            name_buffer as *mut i8,
            size_of::<[i8; 100]>(),
            WriteFlags::NULL_TERMINATE as i32,
            std::ptr::null_mut::<usize>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 14], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"[[Prototype]]\"".as_ptr(),
                    c"std::string(name_buffer)".as_ptr(),
                    rt::literal(b"[[Prototype]]\0"),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            name_buffer as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                );
            }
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
                        c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRuntimeTestReturnsPrototypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RuntimeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnsPrototype".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrRuntimeTestReturnsPrototypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RuntimeTestReturnsPrototypeTest>>(
                    TestFactoryImplVtable::<RuntimeTestReturnsPrototypeTest>::new_runtime_test_returns_prototype_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RuntimeTestReturnsPrototypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUNTIME_TEST_RETURNS_PROTOTYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: RuntimeTestReturnsPrototypeTestVtable {
            destroy: RuntimeTestReturnsPrototypeTest::destroy,
            delete: |p0| unsafe {
                RuntimeTestReturnsPrototypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RuntimeTestReturnsPrototypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let object_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_access_check_callback(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            Some(access_check_plain),
            Local::<Value>::new(),
        );
        let object = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let i_result = DirectHandle::<JSArray>::from_handle(Runtime::get_internal_properties(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<objects::Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<Object>::deref(&raw const object)))).to_handle_checked());
        let result = Utils::to_local_js_array(i_result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result->Length()".as_ptr(),
                &0,
                &Array::length(Local::<Array>::arrow(&raw const result)),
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
                        c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static RUNTIME_TEST_DOES_NOT_RETURN_PROTOTYPE_WHEN_INACESSIBLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_runtime_test_does_not_return_prototype_when_inacessible_test_test_info() {
    *RUNTIME_TEST_DOES_NOT_RETURN_PROTOTYPE_WHEN_INACESSIBLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRuntimeTestDoesNotReturnPrototypeWhenInacessibleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RuntimeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DoesNotReturnPrototypeWhenInacessible".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                45,
            ),
            UniquePtrRuntimeTestDoesNotReturnPrototypeWhenInacessibleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest>>(TestFactoryImplVtable::<RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest>::new_runtime_test_does_not_return_prototype_when_inacessible_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUNTIME_TEST_DOES_NOT_RETURN_PROTOTYPE_WHEN_INACESSIBLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RuntimeTestDoesNotReturnPrototypeWhenInacessibleTestVtable {
        destroy: RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest::destroy,
        delete: |p0| unsafe {
            RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RuntimeTestDoesNotReturnPrototypeWhenInacessibleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTestWasmTableWithoutInstanceTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RuntimeTestWasmTableWithoutInstanceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let initial: u32 = 1;
        let has_maximum = false;
        let maximum: u32 = u32::MAX;
        let table = WasmTableObject::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<WasmTrustedInstanceData>::new(), WASM_ANY_REF.base.to_value_type(), WASM_ANY_REF.base.to_canonical_value_type(), initial, has_maximum, maximum as usize, DirectHandle::<objects::Object>::from_handle_null(FactoryBase::<Factory>::null_value(Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)) as *mut FactoryBase<Factory>)), AddressType::I32, std::ptr::null_mut::<DirectHandle<WasmDispatchTable>>(), MaybeDirectHandle::<Map>::new());
        let result = MaybeDirectHandle::<JSArray>::from_maybe_handle(Runtime::get_internal_properties(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<objects::Object>::from_direct_handle_wasm_table_object(table)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_null()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        72,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.is_null()".as_ptr(),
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
        // ["[[Prototype]]", <map>, "[[Entries]]", <entries>]
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"result.ToHandleChecked()->elements()->length().value()".as_ptr(),
                &4,
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                    JSObject::elements(result.to_handle_checked().arrow().arrow().arrow() as *const JSObject).arrow(),
                )),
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
                        c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let entries = DirectHandle::<objects::Object>::from_handle(objects::Object::get_element(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(result.to_handle_checked()), 3).to_handle_checked());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Cast<JSArray>(*entries)->elements()->length().value()".as_ptr(),
                &1,
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                    JSObject::elements(
                        cast::<TaggedObject, Tagged<JSArray>, JSArray, objects::Object>(entries.deref_object()).arrow()
                            as *const JSObject,
                    )
                    .arrow(),
                )),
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
                        c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static RUNTIME_TEST_WASM_TABLE_WITHOUT_INSTANCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_runtime_test_wasm_table_without_instance_test_test_info() {
    *RUNTIME_TEST_WASM_TABLE_WITHOUT_INSTANCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRuntimeTestWasmTableWithoutInstanceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RuntimeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmTableWithoutInstance".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRuntimeTestWasmTableWithoutInstanceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RuntimeTestWasmTableWithoutInstanceTest>>(TestFactoryImplVtable::<RuntimeTestWasmTableWithoutInstanceTest>::new_runtime_test_wasm_table_without_instance_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RuntimeTestWasmTableWithoutInstanceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUNTIME_TEST_WASM_TABLE_WITHOUT_INSTANCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: RuntimeTestWasmTableWithoutInstanceTestVtable {
        destroy: RuntimeTestWasmTableWithoutInstanceTest::destroy,
        delete: |p0| unsafe {
            RuntimeTestWasmTableWithoutInstanceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RuntimeTestWasmTableWithoutInstanceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
