// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/unscopables-hidden-prototype-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::memory::{UniquePtrUnscopablesHiddenPrototypeTestUnscopablesTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_eq};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_unscopables_hidden_prototype_test;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnscopablesHiddenPrototypeTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl UnscopablesHiddenPrototypeTest {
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
            &raw const UNSCOPABLES_HIDDEN_PROTOTYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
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

    #[inline]
    pub unsafe fn cleanup(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"delete object.x;delete prototype.x;delete object[Symbol.unscopables];delete prototype[Symbol.unscopables];".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnscopablesHiddenPrototypeTestVtable {
    pub destroy: unsafe fn(*mut UnscopablesHiddenPrototypeTest),
    pub delete: unsafe fn(*mut UnscopablesHiddenPrototypeTest),
    pub set_up: unsafe fn(*mut UnscopablesHiddenPrototypeTest),
    pub tear_down: unsafe fn(*mut UnscopablesHiddenPrototypeTest),
    pub test_body: unsafe fn(*mut UnscopablesHiddenPrototypeTest),
    pub setup: unsafe fn(*mut UnscopablesHiddenPrototypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNSCOPABLES_HIDDEN_PROTOTYPE_TEST_VTABLE: rt::Const<(rt::VTable<UnscopablesHiddenPrototypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnscopablesHiddenPrototypeTestVtable {
            destroy: UnscopablesHiddenPrototypeTest::destroy,
            delete: |p0| unsafe {
                UnscopablesHiddenPrototypeTest::destroy(p0);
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
pub struct UnscopablesHiddenPrototypeTestUnscopablesTest {
    pub base: UnscopablesHiddenPrototypeTest,
}

impl UnscopablesHiddenPrototypeTestUnscopablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let current_context = WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::v8_context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        let t0 = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let t1 = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const t0),
                current_context,
            ))),
            current_context,
        ));
        let prototype = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const t1),
                current_context,
            ))),
            current_context,
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set_prototype(
                Local::<Object>::arrow(&raw const object),
                current_context,
                Local::<Value>::from_local_object(prototype)
            )),
            c"object->SetPrototype(current_context, prototype).FromJust()"
        );
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const current_context))),
            current_context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"object".as_ptr(),
            )),
            Local::<Value>::from_local_object(object),
        )
        .from_maybe(&false);
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const current_context))),
            current_context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"prototype".as_ptr(),
            )),
            Local::<Value>::from_local_object(prototype),
        )
        .from_maybe(&false);
        check_eq!(1, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var result;var x = 0;object.x = 1;with (object) {  result = x;}result".as_ptr())), current_context)), c"1 == RunJS(\"var result;\" \"var x = 0;\" \"object.x = 1;\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        check_eq!(2, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var result;var x = 0;prototype.x = 2;with (object) {  result = x;}result".as_ptr())), current_context)), c"2 == RunJS(\"var result;\" \"var x = 0;\" \"prototype.x = 2;\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        check_eq!(0, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var result;var x = 0;object.x = 3;object[Symbol.unscopables] = {x: true};with (object) {  result = x;}result".as_ptr())), current_context)), c"0 == RunJS(\"var result;\" \"var x = 0;\" \"object.x = 3;\" \"object[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        check_eq!(0, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var result;var x = 0;prototype.x = 4;prototype[Symbol.unscopables] = {x: true};with (object) {  result = x;}result".as_ptr())), current_context)), c"0 == RunJS(\"var result;\" \"var x = 0;\" \"prototype.x = 4;\" \"prototype[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        check_eq!(0, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var result;var x = 0;object.x = 5;prototype[Symbol.unscopables] = {x: true};with (object) {  result = x;}result;".as_ptr())), current_context)), c"0 == RunJS(\"var result;\" \"var x = 0;\" \"object.x = 5;\" \"prototype[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result;\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        check_eq!(0, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var result;var x = 0;prototype.x = 6;object[Symbol.unscopables] = {x: true};with (object) {  result = x;}result".as_ptr())), current_context)), c"0 == RunJS(\"var result;\" \"var x = 0;\" \"prototype.x = 6;\" \"object[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnscopablesHiddenPrototypeTestUnscopablesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"UnscopablesHiddenPrototypeTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Unscopables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/unscopables-hidden-prototype-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            get_type_id_unscopables_hidden_prototype_test(),
            SuiteApiResolver::<UnscopablesHiddenPrototypeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/unscopables-hidden-prototype-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<UnscopablesHiddenPrototypeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/unscopables-hidden-prototype-unittest.cc".as_ptr(),
                25,
            ),
            UniquePtrUnscopablesHiddenPrototypeTestUnscopablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnscopablesHiddenPrototypeTestUnscopablesTest>>(TestFactoryImplVtable::<UnscopablesHiddenPrototypeTestUnscopablesTest>::new_unscopables_hidden_prototype_test_unscopables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnscopablesHiddenPrototypeTestUnscopablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnscopablesHiddenPrototypeTest::construct(this as *mut UnscopablesHiddenPrototypeTest);
        *(this as *mut *const rt::Table) =
            &raw const UNSCOPABLES_HIDDEN_PROTOTYPE_TEST_UNSCOPABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnscopablesHiddenPrototypeTest::destroy(this as *mut UnscopablesHiddenPrototypeTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnscopablesHiddenPrototypeTestUnscopablesTestVtable {
    pub destroy: unsafe fn(*mut UnscopablesHiddenPrototypeTestUnscopablesTest),
    pub delete: unsafe fn(*mut UnscopablesHiddenPrototypeTestUnscopablesTest),
    pub set_up: unsafe fn(*mut UnscopablesHiddenPrototypeTestUnscopablesTest),
    pub tear_down: unsafe fn(*mut UnscopablesHiddenPrototypeTestUnscopablesTest),
    pub test_body: unsafe fn(*mut UnscopablesHiddenPrototypeTestUnscopablesTest),
    pub setup: unsafe fn(*mut UnscopablesHiddenPrototypeTestUnscopablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNSCOPABLES_HIDDEN_PROTOTYPE_TEST_UNSCOPABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<UnscopablesHiddenPrototypeTestUnscopablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnscopablesHiddenPrototypeTestUnscopablesTestVtable {
        destroy: UnscopablesHiddenPrototypeTestUnscopablesTest::destroy,
        delete: |p0| unsafe {
            UnscopablesHiddenPrototypeTestUnscopablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnscopablesHiddenPrototypeTestUnscopablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
