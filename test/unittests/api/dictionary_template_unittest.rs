// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/dictionary-template-unittest.cc

use std::ptr;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Int32, Integer, NewStringType, Number, String};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::DictionaryTemplate;
use crate::include::v8_value::Value;
use crate::lib::math::isnan_f64;
use crate::lib::memory::{
    UniquePtrDictionaryTemplateTestHoleNanCanonicalizationTest, UniquePtrDictionaryTemplateTestPrototypeContextTest,
    UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest,
    UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest,
    UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest,
    UniquePtrDictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::macros::bit_cast;
use crate::src::common::globals::HOLE_NAN_INT64_STATIC;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_false_2, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn v8_str(isolate: Ptr<Isolate>, x: Ptr<i8>) -> Local<String> {
    Ptr::to(&mut String::new_from_utf8(isolate, x, NewStringType::Normal, -1)).to_local_checked()
}

pub unsafe fn v8_int(isolate: Ptr<Isolate>, x: i32) -> Local<Integer> { Integer::make(isolate, x) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest {
    pub base: TestWithContext,
}

rt::derives!(DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest, base: TestWithContext);

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let tpl = DictionaryTemplate::make(TestWithIsolate::isolate(self), span::from_arr::<2>(PROPERTY_NAMES.p()));
        let mut values = rt::room!([MaybeLocal<Value>; 2]);
        rt::construct_array(values.p().cast::<MaybeLocal<Value>>(), rt::len(values.p()), |e_1| {
            *e_1.m() = MaybeLocal::<Value>::new()
        });
        let instance = tpl.new_instance(self.context(), span::from_arr(values.p()));
        expect_false!(
            instance.base.is_empty(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance.IsEmpty()",
            35
        );
        expect_false!(
            instance
                .has_own_property(self.context(), Local::from_local(v8_str(TestWithIsolate::isolate(self), c"a".p())))
                .to_checked(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance->HasOwnProperty(context(), v8_str(isolate(), \"a\")).ToChecked()",
            37
        );
        expect_false_2!(
            instance
                .has_own_property(self.context(), Local::from_local(v8_str(TestWithIsolate::isolate(self), c"b".p())))
                .to_checked(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance->HasOwnProperty(context(), v8_str(isolate(), \"b\")).ToChecked()",
            39
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DictionaryTemplateTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetPropertiesAndInstantiateWithoutValues".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 27)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), 27), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), 27), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest>(TestFactoryImpl::<DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest>::new_dictionary_template_test_set_properties_and_instantiate_without_values_test())).0).release().cast())
    };
}

pub static PROPERTY_NAMES: rt::Const<[string_view; 2]> = rt::Const::new([string_view::of(c"a"), string_view::of(c"b")]);

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITHOUT_VALUES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest),
    pub delete: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest),
    pub set_up: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest),
    pub tear_down: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest),
    pub test_body: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest),
    pub setup: unsafe fn(
        *mut DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITHOUT_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DictionaryTemplateTestSetPropertiesAndInstantiateWithoutValuesTestVtable {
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
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest {
    pub base: TestWithContext,
}

rt::derives!(DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest, base: TestWithContext);

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let tpl =
            DictionaryTemplate::make(TestWithIsolate::isolate(self), span::from_arr::<2>(TEST_BODY_PROPERTY_NAMES.p()));
        let mut values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::<Value>::new(),
            MaybeLocal::from_local_2(v8_str(TestWithIsolate::isolate(self), c"b_value".p())),
        ];
        let instance = tpl.new_instance(self.context(), span::from_arr(values.p()));
        expect_false!(
            instance.base.is_empty(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance.IsEmpty()",
            50
        );
        expect_false!(
            instance
                .has_own_property(self.context(), Local::from_local(v8_str(TestWithIsolate::isolate(self), c"a".p())))
                .to_checked(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance->HasOwnProperty(context(), v8_str(isolate(), \"a\")).ToChecked()",
            52
        );
        expect_true_2!(
            instance
                .has_own_property(self.context(), Local::from_local(v8_str(TestWithIsolate::isolate(self), c"b".p())))
                .to_checked(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance->HasOwnProperty(context(), v8_str(isolate(), \"b\")).ToChecked()",
            54
        );
    }
}

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_SOME_VALUES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_dictionary_template_test_set_properties_and_instantiate_with_some_values_test_test_info() {
    *DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_SOME_VALUES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DictionaryTemplateTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetPropertiesAndInstantiateWithSomeValues".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 42)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), 42), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), 42), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest>(TestFactoryImpl::<DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest>::new_dictionary_template_test_set_properties_and_instantiate_with_some_values_test())).0).release().cast())
    };
}

pub static TEST_BODY_PROPERTY_NAMES: rt::Const<[string_view; 2]> =
    rt::Const::new([string_view::of(c"a"), string_view::of(c"b")]);

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_SOME_VALUES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest),
    pub delete: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest),
    pub set_up: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest),
    pub tear_down: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest),
    pub test_body: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest),
    pub setup: unsafe fn(
        *mut DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_SOME_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DictionaryTemplateTestSetPropertiesAndInstantiateWithSomeValuesTestVtable {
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
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest {
    pub base: TestWithContext,
}

rt::derives!(DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest, base: TestWithContext);

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let tpl = DictionaryTemplate::make(
            TestWithIsolate::isolate(self),
            span::from_arr::<2>(
                DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_TEST_BODY_PROPERTY_NAMES
                    .p(),
            ),
        );
        let mut values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::from_local_2(v8_str(TestWithIsolate::isolate(self), c"a_value".p())),
            MaybeLocal::from_local_2(v8_str(TestWithIsolate::isolate(self), c"b_value".p())),
        ];
        let instance = tpl.new_instance(self.context(), span::from_arr(values.p()));
        expect_false!(
            instance.base.is_empty(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance.IsEmpty()",
            66
        );
        expect_true!(
            instance
                .has_own_property(self.context(), Local::from_local(v8_str(TestWithIsolate::isolate(self), c"a".p())))
                .to_checked(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance->HasOwnProperty(context(), v8_str(isolate(), \"a\")).ToChecked()",
            68
        );
        expect_true_2!(
            instance
                .has_own_property(self.context(), Local::from_local(v8_str(TestWithIsolate::isolate(self), c"b".p())))
                .to_checked(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance->HasOwnProperty(context(), v8_str(isolate(), \"b\")).ToChecked()",
            70
        );
    }
}

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_dictionary_template_test_set_properties_and_instantiate_with_all_values_test_test_info() {
    *DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DictionaryTemplateTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetPropertiesAndInstantiateWithAllValues".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 57)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), 57), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), 57), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest>(TestFactoryImpl::<DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest>::new_dictionary_template_test_set_properties_and_instantiate_with_all_values_test())).0).release().cast())
    };
}

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_TEST_BODY_PROPERTY_NAMES:
    rt::Const<[string_view; 2]> = rt::Const::new([string_view::of(c"a"), string_view::of(c"b")]);

impl DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest),
    pub delete: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest),
    pub set_up: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest),
    pub tear_down: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest),
    pub test_body: unsafe fn(*mut DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest),
    pub setup: unsafe fn(
        *mut DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEMPLATE_TEST_SET_PROPERTIES_AND_INSTANTIATE_WITH_ALL_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DictionaryTemplateTestSetPropertiesAndInstantiateWithAllValuesTestVtable {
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
pub struct DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest {
    pub base: TestWithContext,
}

rt::derives!(DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest, base: TestWithContext);

impl DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let tpl = DictionaryTemplate::make(TestWithIsolate::isolate(self), span::from_arr::<2>(DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_TEST_BODY_PROPERTY_NAMES.p()));
        let boxed_int: i32 = 1 << 31;
        let mut values: [MaybeLocal<Value>; 2] =
            [MaybeLocal::<Value>::new(), MaybeLocal::from_local_2(v8_int(TestWithIsolate::isolate(self), boxed_int))];
        let instance1 = tpl.new_instance(self.context(), span::from_arr(values.p()));
        let value1 = Ptr::to(
            &mut instance1.get(self.context(), Local::from_local(v8_str(TestWithIsolate::isolate(self), c"a".p()))),
        )
        .to_local_checked();
        expect_eq!(
            Ptr::to(&mut Int32::cast(value1.deref().cast()).value()),
            boxed_int.p(),
            i32,
            i32,
            c"Int32::Cast(*value1)->Value()",
            c"kBoxedInt",
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            86
        );
        // Now transition from a boxed int to a SMI.
        let smi: i32 = 42;
        values[1] = MaybeLocal::from_local_2(v8_int(TestWithIsolate::isolate(self), smi));
        let instance2 = tpl.new_instance(self.context(), span::from_arr(values.p()));
        let value2 = Ptr::to(
            &mut instance2.get(self.context(), Local::from_local(v8_str(TestWithIsolate::isolate(self), c"a".p()))),
        )
        .to_local_checked();
        expect_eq!(
            Ptr::to(&mut Int32::cast(value2.deref().cast()).value()),
            smi.p(),
            i32,
            i32,
            c"Int32::Cast(*value2)->Value()",
            c"kSmi",
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            95
        );
        // Now from SMI back to a boxed int again, just in case.
        values[1] = MaybeLocal::from_local_2(v8_int(TestWithIsolate::isolate(self), boxed_int));
        let instance3 = tpl.new_instance(self.context(), span::from_arr(values.p()));
        let value3 = Ptr::to(
            &mut instance3.get(self.context(), Local::from_local(v8_str(TestWithIsolate::isolate(self), c"a".p()))),
        )
        .to_local_checked();
        expect_eq_2!(
            Ptr::to(&mut Int32::cast(value3.deref().cast()).value()),
            boxed_int.p(),
            i32,
            i32,
            c"Int32::Cast(*value3)->Value()",
            c"kBoxedInt",
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            103
        );
    }
}

pub static DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_dictionary_template_test_test_property_transition_with_different_representation_test_test_info() {
    *DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DictionaryTemplateTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestPropertyTransitionWithDifferentRepresentation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 74)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), 74), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), 74), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest>(TestFactoryImpl::<DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest>::new_dictionary_template_test_test_property_transition_with_different_representation_test())).0).release().cast())
    };
}

pub static DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_TEST_BODY_PROPERTY_NAMES: rt::Const<[string_view; 2]> = rt::Const::new([string_view::of(c"q"), string_view::of(c"a")]);

impl DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest),
    pub delete: unsafe fn(*mut DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest),
    pub set_up: unsafe fn(*mut DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest),
    pub tear_down: unsafe fn(*mut DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest),
    pub test_body: unsafe fn(*mut DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest),
    pub setup: unsafe fn(
        *mut DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEMPLATE_TEST_TEST_PROPERTY_TRANSITION_WITH_DIFFERENT_REPRESENTATION_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DictionaryTemplateTestTestPropertyTransitionWithDifferentRepresentationTestVtable {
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
pub struct DictionaryTemplateTestPrototypeContextTest {
    pub base: TestWithContext,
}

rt::derives!(DictionaryTemplateTestPrototypeContextTest, base: TestWithContext);

impl DictionaryTemplateTestPrototypeContextTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let tpl = DictionaryTemplate::make(
            TestWithIsolate::isolate(self),
            span::from_arr::<2>(DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_TEST_BODY_PROPERTY_NAMES.p()),
        );
        let mut fast_values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::from_local_2(v8_str(TestWithIsolate::isolate(self), c"a_value".p())),
            MaybeLocal::from_local_2(v8_str(TestWithIsolate::isolate(self), c"b_value".p())),
        ];
        let mut slow_values: [MaybeLocal<Value>; 2] = [
            MaybeLocal::<Value>::new(),
            MaybeLocal::from_local_2(v8_str(TestWithIsolate::isolate(self), c"b_value".p())),
        ];
        let instance1 = tpl.new_instance(self.context(), span::from_arr(fast_values.p()));
        let object1 = Object::make(TestWithIsolate::isolate(self));
        let instance2: Local<Object>;
        let instance3: Local<Object>;
        let object2: Local<Object>;
        {
            let context2 = Context::make(
                TestWithIsolate::isolate(self),
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(scope = ContextScope::construct(context2));
            instance2 = tpl.new_instance(context2, span::from_arr(fast_values.p()));
            instance3 = tpl.new_instance(context2, span::from_arr(slow_values.p()));
            object2 = Object::make(TestWithIsolate::isolate(self));
        }
        expect_true!(
            instance1.get_prototype().eq(Ptr::to(&mut object1.get_prototype())),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance1->GetPrototype() == object1->GetPrototype()",
            131
        );
        expect_true!(
            instance2.get_prototype().eq(Ptr::to(&mut object2.get_prototype())),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance2->GetPrototype() == object2->GetPrototype()",
            132
        );
        expect_false!(
            instance1.get_prototype().eq(Ptr::to(&mut instance2.get_prototype())),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance1->GetPrototype() == instance2->GetPrototype()",
            134
        );
        expect_true_2!(
            instance2.get_prototype().eq(Ptr::to(&mut instance3.get_prototype())),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance2->GetPrototype() == instance3->GetPrototype()",
            135
        );
    }
}

pub static DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_dictionary_template_test_prototype_context_test_test_info() {
    *DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DictionaryTemplateTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrototypeContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 106)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), 106), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), 106), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDictionaryTemplateTestPrototypeContextTest>(TestFactoryImpl::<DictionaryTemplateTestPrototypeContextTest>::new_dictionary_template_test_prototype_context_test())).0).release().cast())
    };
}

pub static DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_TEST_BODY_PROPERTY_NAMES: rt::Const<[string_view; 2]> =
    rt::Const::new([string_view::of(c"a"), string_view::of(c"b")]);

impl DictionaryTemplateTestPrototypeContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestPrototypeContextTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTestPrototypeContextTest),
    pub delete: unsafe fn(*mut DictionaryTemplateTestPrototypeContextTest),
    pub set_up: unsafe fn(*mut DictionaryTemplateTestPrototypeContextTest),
    pub tear_down: unsafe fn(*mut DictionaryTemplateTestPrototypeContextTest),
    pub test_body: unsafe fn(*mut DictionaryTemplateTestPrototypeContextTest),
    pub setup: unsafe fn(*mut DictionaryTemplateTestPrototypeContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEMPLATE_TEST_PROTOTYPE_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTestPrototypeContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DictionaryTemplateTestPrototypeContextTestVtable {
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
pub struct DictionaryTemplateTestHoleNanCanonicalizationTest {
    pub base: TestWithContext,
}

rt::derives!(DictionaryTemplateTestHoleNanCanonicalizationTest, base: TestWithContext);

impl DictionaryTemplateTestHoleNanCanonicalizationTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let tpl = DictionaryTemplate::make(
            TestWithIsolate::isolate(self),
            span::from_arr::<1>(DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_TEST_BODY_PROPERTY_NAMES.p()),
        );
        // 1. Create first instance with a normal double to seed the map cache with
        // double representation and const property details.
        let mut values1: [MaybeLocal<Value>; 1] =
            [MaybeLocal::from_local_2(Number::make_f64(TestWithIsolate::isolate(self), 1.25))];
        let instance1 = tpl.new_instance(self.context(), span::from_arr(values1.p()));
        expect_false!(
            instance1.base.is_empty(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance1.IsEmpty()",
            149
        );
        // 2. Create second instance reusing cached map with the hole-NaN bit pattern.
        let hole_nan = bit_cast::<f64, usize>(HOLE_NAN_INT64_STATIC.p());
        let mut values2: [MaybeLocal<Value>; 1] =
            [MaybeLocal::from_local_2(Number::make_f64(TestWithIsolate::isolate(self), hole_nan))];
        let instance2 = tpl.new_instance(self.context(), span::from_arr(values2.p()));
        expect_false!(
            instance2.base.is_empty(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance2.IsEmpty()",
            155
        );
        let value2 = Ptr::to(
            &mut instance2.get(self.context(), Local::from_local(v8_str(TestWithIsolate::isolate(self), c"a".p()))),
        )
        .to_local_checked();
        expect_true!(
            value2.is_number(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"value2->IsNumber()",
            159
        );
        let val2 = value2.as_number().value();
        expect_true!(
            isnan_f64(val2),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"std::isnan(val2)",
            161
        );
        // The property must be mutable and not in Read-Only space.
        expect_true!(
            instance2
                .set(
                    self.context(),
                    Local::from_local(v8_str(TestWithIsolate::isolate(self), c"a".p())),
                    Local::from_local_number(Number::make_f64(TestWithIsolate::isolate(self), 42.5))
                )
                .to_checked(),
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            c"instance2 ->Set(context(), v8_str(isolate(), \"a\"), v8::Number::New(isolate(), 42.5)) .ToChecked()",
            167
        );
        let value2_mutated = Ptr::to(
            &mut instance2.get(self.context(), Local::from_local(v8_str(TestWithIsolate::isolate(self), c"a".p()))),
        )
        .to_local_checked();
        expect_eq_2!(
            Ptr::to(&mut value2_mutated.as_number().value()),
            Ptr::to(&mut 42.5),
            f64,
            f64,
            c"value2_mutated.As<v8::Number>()->Value()",
            c"42.5",
            c"../../test/unittests/api/dictionary-template-unittest.cc",
            170
        );
    }
}

pub static DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dictionary_template_test_hole_nan_canonicalization_test_test_info() {
    *DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DictionaryTemplateTest".p(), rt::zeroed!(allocator<i8>))).0), c"HoleNanCanonicalization".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 138)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), 138), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/dictionary-template-unittest.cc".p(), 138), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDictionaryTemplateTestHoleNanCanonicalizationTest>(TestFactoryImpl::<DictionaryTemplateTestHoleNanCanonicalizationTest>::new_dictionary_template_test_hole_nan_canonicalization_test())).0).release().cast())
    };
}

pub static DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_TEST_BODY_PROPERTY_NAMES: rt::Const<
    [string_view; 1],
> = rt::Const::new([string_view::of(c"a")]);

impl DictionaryTemplateTestHoleNanCanonicalizationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTestHoleNanCanonicalizationTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTestHoleNanCanonicalizationTest),
    pub delete: unsafe fn(*mut DictionaryTemplateTestHoleNanCanonicalizationTest),
    pub set_up: unsafe fn(*mut DictionaryTemplateTestHoleNanCanonicalizationTest),
    pub tear_down: unsafe fn(*mut DictionaryTemplateTestHoleNanCanonicalizationTest),
    pub test_body: unsafe fn(*mut DictionaryTemplateTestHoleNanCanonicalizationTest),
    pub setup: unsafe fn(*mut DictionaryTemplateTestHoleNanCanonicalizationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEMPLATE_TEST_HOLE_NAN_CANONICALIZATION_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTestHoleNanCanonicalizationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DictionaryTemplateTestHoleNanCanonicalizationTestVtable {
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
