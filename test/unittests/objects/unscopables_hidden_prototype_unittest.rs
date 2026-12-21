// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/unscopables-hidden-prototype-unittest.cc

use std::ptr;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::lib::memory::{UniquePtrUnscopablesHiddenPrototypeTestUnscopablesTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_unscopables_hidden_prototype_test;
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithContext, TestWithIsolate, TestWithPlatform, WithIsolateMixin,
};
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
pub struct UnscopablesHiddenPrototypeTest {
    pub base: TestWithContext,
}

rt::derives!(UnscopablesHiddenPrototypeTest, base: TestWithContext);

impl UnscopablesHiddenPrototypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(UNSCOPABLES_HIDDEN_PROTOTYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    #[inline]
    pub unsafe fn cleanup(&self) {
        TestWithIsolate::run_js(self, c"delete object.x;delete prototype.x;delete object[Symbol.unscopables];delete prototype[Symbol.unscopables];".p());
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
        type_info: ptr::null(),
        slots: UnscopablesHiddenPrototypeTestVtable {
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
pub struct UnscopablesHiddenPrototypeTestUnscopablesTest {
    pub base: UnscopablesHiddenPrototypeTest,
}

rt::derives!(UnscopablesHiddenPrototypeTestUnscopablesTest, base: UnscopablesHiddenPrototypeTest);

impl UnscopablesHiddenPrototypeTestUnscopablesTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let current_context = self.v8_context();
        let t0 = FunctionTemplate::make(
            isolate,
            None,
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
        let t1 = FunctionTemplate::make(
            isolate,
            None,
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
        let object = Ptr::to(
            &mut Ptr::to(&mut t0.get_function(current_context)).to_local_checked().new_instance(current_context),
        )
        .to_local_checked();
        let prototype = Ptr::to(
            &mut Ptr::to(&mut t1.get_function(current_context)).to_local_checked().new_instance(current_context),
        )
        .to_local_checked();
        check!(
            Ptr::to(&mut object.set_prototype(current_context, Local::from_local_object(prototype))).from_just_move(),
            c"object->SetPrototype(current_context, prototype).FromJust()"
        );
        current_context
            .global()
            .set(
                current_context,
                Local::from_local(TestWithIsolate::new_string(self, c"object".p())),
                Local::from_local_object(object),
            )
            .from_maybe(Ptr::to(&mut false));
        current_context
            .global()
            .set(
                current_context,
                Local::from_local(TestWithIsolate::new_string(self, c"prototype".p())),
                Local::from_local_object(prototype),
            )
            .from_maybe(Ptr::to(&mut false));
        check_eq!(1, Ptr::to(&mut TestWithIsolate::run_js(self, c"var result;var x = 0;object.x = 1;with (object) {  result = x;}result".p()).int32_value(current_context)).from_just_move(), c"1 == RunJS(\"var result;\" \"var x = 0;\" \"object.x = 1;\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        self.cleanup();
        check_eq!(2, Ptr::to(&mut TestWithIsolate::run_js(self, c"var result;var x = 0;prototype.x = 2;with (object) {  result = x;}result".p()).int32_value(current_context)).from_just_move(), c"2 == RunJS(\"var result;\" \"var x = 0;\" \"prototype.x = 2;\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        self.cleanup();
        check_eq!(0, Ptr::to(&mut TestWithIsolate::run_js(self, c"var result;var x = 0;object.x = 3;object[Symbol.unscopables] = {x: true};with (object) {  result = x;}result".p()).int32_value(current_context)).from_just_move(), c"0 == RunJS(\"var result;\" \"var x = 0;\" \"object.x = 3;\" \"object[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        self.cleanup();
        check_eq!(0, Ptr::to(&mut TestWithIsolate::run_js(self, c"var result;var x = 0;prototype.x = 4;prototype[Symbol.unscopables] = {x: true};with (object) {  result = x;}result".p()).int32_value(current_context)).from_just_move(), c"0 == RunJS(\"var result;\" \"var x = 0;\" \"prototype.x = 4;\" \"prototype[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        self.cleanup();
        check_eq!(0, Ptr::to(&mut TestWithIsolate::run_js(self, c"var result;var x = 0;object.x = 5;prototype[Symbol.unscopables] = {x: true};with (object) {  result = x;}result;".p()).int32_value(current_context)).from_just_move(), c"0 == RunJS(\"var result;\" \"var x = 0;\" \"object.x = 5;\" \"prototype[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result;\") ->Int32Value(current_context) .FromJust()");
        self.cleanup();
        check_eq!(0, Ptr::to(&mut TestWithIsolate::run_js(self, c"var result;var x = 0;prototype.x = 6;object[Symbol.unscopables] = {x: true};with (object) {  result = x;}result".p()).int32_value(current_context)).from_just_move(), c"0 == RunJS(\"var result;\" \"var x = 0;\" \"prototype.x = 6;\" \"object[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnscopablesHiddenPrototypeTest".p(), rt::zeroed!(allocator<i8>))).0), c"Unscopables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/unscopables-hidden-prototype-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 25)).0), get_type_id_unscopables_hidden_prototype_test(), SuiteApiResolver::<UnscopablesHiddenPrototypeTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/unscopables-hidden-prototype-unittest.cc".p(), 25), SuiteApiResolver::<UnscopablesHiddenPrototypeTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/unscopables-hidden-prototype-unittest.cc".p(), 25), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnscopablesHiddenPrototypeTestUnscopablesTest>(TestFactoryImpl::<UnscopablesHiddenPrototypeTestUnscopablesTest>::new_unscopables_hidden_prototype_test_unscopables_test())).0).release().cast())
    };
}

impl UnscopablesHiddenPrototypeTestUnscopablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnscopablesHiddenPrototypeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNSCOPABLES_HIDDEN_PROTOTYPE_TEST_UNSCOPABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnscopablesHiddenPrototypeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnscopablesHiddenPrototypeTestUnscopablesTestVtable {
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
