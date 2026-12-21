// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/elements-kind-unittest.cc

use std::ptr;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::memory::{
    UniquePtrElementsKindTestIsFastPackedElementsKindTest, UniquePtrElementsKindTestIsHoleyElementsKindForReadTest,
    UniquePtrElementsKindTestIsHoleyElementsKindTest,
    UniquePtrElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest,
    UniquePtrElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest,
    UniquePtrElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest,
    UniquePtrElementsKindTestJSArrayAddingElementsTest, UniquePtrElementsKindTestJSArrayAddingPropertiesTest,
    UniquePtrElementsKindTestJSArraySetLengthDictionaryElementsTest,
    UniquePtrElementsKindTestJSObjectAddingElementsTest, UniquePtrElementsKindTestJSObjectAddingPropertiesTest,
    UniquePtrElementsKindTestJSObjectInObjectAddingPropertiesTest,
    UniquePtrElementsKindTestSystemPointerElementsKindTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{check, check_eq, check_eq_5, check_le, check_ne_2, v8_fatal};
use crate::src::common::globals::{
    AllocationType, LanguageMode, NewJSObjectType, SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2, ShouldThrow,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::heap::factory::ArrayStorageAllocationMode;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_byte_size, elements_kind_to_shift_size, is_fast_packed_elements_kind,
    is_holey_elements_kind, is_holey_elements_kind_for_read,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::union::Number;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_3, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

//
// Helper functions.

pub unsafe fn equals<T: Copy, M: Copy>(isolate: Ptr<Isolate>, left: DirectHandle<T>, right: Handle_2<M>) -> bool {
    if left.deref().base.base.eq(right.deref().base.base) {
        return true;
    }
    Ptr::to(&mut Object::equals(
        isolate,
        cast::<Object, T, _, _>(left),
        DirectHandle::from_handle(cast::<Object, M, _, Handle<Object>>(right)),
    ))
    .from_just_move()
}

pub unsafe fn equals_tagged<M: Copy, T: Copy>(isolate: Ptr<Isolate>, left: Tagged<T>, right: Handle_2<M>) -> bool {
    equals(isolate, direct_handle_tagged::<T, _, Handle_2<T>>(left, isolate), right)
}

pub unsafe fn elements_kind_is_holey_elements_kind_for_read(kind: ElementsKind) -> bool {
    match kind {
        ElementsKind::HOLEY_SMI_ELEMENTS
        | ElementsKind::HOLEY_ELEMENTS
        | ElementsKind::HOLEY_DOUBLE_ELEMENTS
        | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
        | ElementsKind::HOLEY_SEALED_ELEMENTS
        | ElementsKind::HOLEY_FROZEN_ELEMENTS => true,
        _ => false,
    }
}

pub unsafe fn elements_kind_is_holey_elements_kind(kind: ElementsKind) -> bool {
    match kind {
        ElementsKind::HOLEY_SMI_ELEMENTS | ElementsKind::HOLEY_ELEMENTS | ElementsKind::HOLEY_DOUBLE_ELEMENTS => true,
        _ => false,
    }
}

pub unsafe fn elements_kind_is_fast_packed_elements_kind(kind: ElementsKind) -> bool {
    match kind {
        ElementsKind::PACKED_SMI_ELEMENTS | ElementsKind::PACKED_ELEMENTS | ElementsKind::PACKED_DOUBLE_ELEMENTS => {
            true
        }
        _ => false,
    }
}

//
// Tests

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestSystemPointerElementsKindTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestSystemPointerElementsKindTest, base: TestWithContext);

impl ElementsKindTestSystemPointerElementsKindTest {
    pub unsafe fn test_body(&self) {
        let _cmp = elements_kind_to_shift_size(ElementsKind::SYSTEM_POINTER_ELEMENTS) == SYSTEM_POINTER_SIZE_LOG2;
        rt::check!(_cmp, v8_fatal, c"ElementsKindToShiftSize(SYSTEM_POINTER_ELEMENTS) == kSystemPointerSizeLog2");
        let _cmp = elements_kind_to_byte_size(ElementsKind::SYSTEM_POINTER_ELEMENTS) == SYSTEM_POINTER_SIZE;
        rt::check!(_cmp, v8_fatal, c"ElementsKindToByteSize(SYSTEM_POINTER_ELEMENTS) == kSystemPointerSize");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"SystemPointerElementsKind".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 96)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 96), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 96), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestSystemPointerElementsKindTest>(TestFactoryImpl::<ElementsKindTestSystemPointerElementsKindTest>::new_elements_kind_test_system_pointer_elements_kind_test())).0).release().cast())
    };
}

impl ElementsKindTestSystemPointerElementsKindTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ELEMENTS_KIND_TEST_SYSTEM_POINTER_ELEMENTS_KIND_TEST_VTABLE));
        //
        // Tests
        //
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestSystemPointerElementsKindTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestSystemPointerElementsKindTest),
    pub delete: unsafe fn(*mut ElementsKindTestSystemPointerElementsKindTest),
    pub set_up: unsafe fn(*mut ElementsKindTestSystemPointerElementsKindTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestSystemPointerElementsKindTest),
    pub test_body: unsafe fn(*mut ElementsKindTestSystemPointerElementsKindTest),
    pub setup: unsafe fn(*mut ElementsKindTestSystemPointerElementsKindTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_SYSTEM_POINTER_ELEMENTS_KIND_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestSystemPointerElementsKindTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestSystemPointerElementsKindTestVtable {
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
pub struct ElementsKindTestJSObjectAddingPropertiesTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestJSObjectAddingPropertiesTest, base: TestWithContext);

impl ElementsKindTestJSObjectAddingPropertiesTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let empty_fixed_array = factory.empty_fixed_array();
        let empty_property_array = factory.empty_property_array();
        let function = <DirectHandle<JSFunction>>::from_handle(
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
        );
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(self),
        );
        let object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let previous_map = <DirectHandle<Map>>::with_object(object.map(), TestWithIsolate::i_isolate(self));
        let _cmp = matches!(previous_map.elements_kind(), ElementsKind::HOLEY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == previous_map->elements_kind()");
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.property_array(), empty_property_array),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.elements(), empty_fixed_array),
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        let name = TestWithIsolate::make_name(self, c"property".p(), 0);
        JSObject::define_property_or_element_ignore_attributes(
            object,
            DirectHandle::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        check_ne_2!(object.map(), previous_map.deref(), c"object->map() != *previous_map");
        let _cmp = matches!(object.map().elements_kind(), ElementsKind::HOLEY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        check_le!(
            1,
            *Ptr::to(&mut object.property_array().length()).value_move(),
            c"1u <= object->property_array()->length().value()"
        );
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.elements(), empty_fixed_array),
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
    }
}

pub static ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_object_adding_properties_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSObjectAddingProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 102)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 102), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 102), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestJSObjectAddingPropertiesTest>(TestFactoryImpl::<ElementsKindTestJSObjectAddingPropertiesTest>::new_elements_kind_test_js_object_adding_properties_test())).0).release().cast())
    };
}

impl ElementsKindTestJSObjectAddingPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSObjectAddingPropertiesTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestJSObjectAddingPropertiesTest),
    pub delete: unsafe fn(*mut ElementsKindTestJSObjectAddingPropertiesTest),
    pub set_up: unsafe fn(*mut ElementsKindTestJSObjectAddingPropertiesTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestJSObjectAddingPropertiesTest),
    pub test_body: unsafe fn(*mut ElementsKindTestJSObjectAddingPropertiesTest),
    pub setup: unsafe fn(*mut ElementsKindTestJSObjectAddingPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestJSObjectAddingPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestJSObjectAddingPropertiesTestVtable {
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
pub struct ElementsKindTestJSObjectInObjectAddingPropertiesTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestJSObjectInObjectAddingPropertiesTest, base: TestWithContext);

impl ElementsKindTestJSObjectInObjectAddingPropertiesTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let empty_fixed_array = factory.empty_fixed_array();
        let empty_property_array = factory.empty_property_array();
        let function = <DirectHandle<JSFunction>>::from_handle(
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
        );
        let nof_inobject_properties: i32 = 10;
        // Force in object properties by changing the expected_nof_properties
        // (we always reserve 8 inobject properties slack on top).
        function.shared().set_expected_nof_properties((nof_inobject_properties - 8) as u8);
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(self),
        );
        let object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let previous_map = <DirectHandle<Map>>::with_object(object.map(), TestWithIsolate::i_isolate(self));
        let _cmp = matches!(previous_map.elements_kind(), ElementsKind::HOLEY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == previous_map->elements_kind()");
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.property_array(), empty_property_array),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.elements(), empty_fixed_array),
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
        // We have reserved space for in-object properties, hence adding up to
        // |nof_inobject_properties| will not create a property store.
        for i in 0..nof_inobject_properties {
            let name = TestWithIsolate::make_name(self, c"property".p(), i);
            JSObject::define_property_or_element_ignore_attributes(
                object,
                DirectHandle::from_direct_handle(name),
                value,
                NONE,
            )
            .check();
        }
        check_ne_2!(object.map(), previous_map.deref(), c"object->map() != *previous_map");
        let _cmp = matches!(object.map().elements_kind(), ElementsKind::HOLEY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.property_array(), empty_property_array),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.elements(), empty_fixed_array),
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
        // Adding one more property will not fit in the in-object properties, thus
        // creating a property store.
        let index = nof_inobject_properties + 1;
        let name = TestWithIsolate::make_name(self, c"property".p(), index);
        JSObject::define_property_or_element_ignore_attributes(
            object,
            DirectHandle::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        check_ne_2!(object.map(), previous_map.deref(), c"object->map() != *previous_map");
        let _cmp = matches!(object.map().elements_kind(), ElementsKind::HOLEY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        // There must be at least 1 element in the properties store.
        check_le!(
            1,
            *Ptr::to(&mut object.property_array().length()).value_move(),
            c"1u <= object->property_array()->length().value()"
        );
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.elements(), empty_fixed_array),
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
    }
}

pub static ELEMENTS_KIND_TEST_JS_OBJECT_IN_OBJECT_ADDING_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_object_in_object_adding_properties_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_OBJECT_IN_OBJECT_ADDING_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSObjectInObjectAddingProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 129)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 129), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 129), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestJSObjectInObjectAddingPropertiesTest>(TestFactoryImpl::<ElementsKindTestJSObjectInObjectAddingPropertiesTest>::new_elements_kind_test_js_object_in_object_adding_properties_test())).0).release().cast())
    };
}

impl ElementsKindTestJSObjectInObjectAddingPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ELEMENTS_KIND_TEST_JS_OBJECT_IN_OBJECT_ADDING_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSObjectInObjectAddingPropertiesTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestJSObjectInObjectAddingPropertiesTest),
    pub delete: unsafe fn(*mut ElementsKindTestJSObjectInObjectAddingPropertiesTest),
    pub set_up: unsafe fn(*mut ElementsKindTestJSObjectInObjectAddingPropertiesTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestJSObjectInObjectAddingPropertiesTest),
    pub test_body: unsafe fn(*mut ElementsKindTestJSObjectInObjectAddingPropertiesTest),
    pub setup:
        unsafe fn(*mut ElementsKindTestJSObjectInObjectAddingPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_JS_OBJECT_IN_OBJECT_ADDING_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestJSObjectInObjectAddingPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestJSObjectInObjectAddingPropertiesTestVtable {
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
pub struct ElementsKindTestJSObjectAddingElementsTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestJSObjectAddingElementsTest, base: TestWithContext);

impl ElementsKindTestJSObjectAddingElementsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let empty_fixed_array = factory.empty_fixed_array();
        let empty_property_array = factory.empty_property_array();
        let function = <DirectHandle<JSFunction>>::from_handle(
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
        );
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(self),
        );
        let object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let previous_map = <DirectHandle<Map>>::with_object(object.map(), TestWithIsolate::i_isolate(self));
        let _cmp = matches!(previous_map.elements_kind(), ElementsKind::HOLEY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == previous_map->elements_kind()");
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.property_array(), empty_property_array),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.elements(), empty_fixed_array),
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
        // Adding an indexed element initializes the elements array.
        let mut name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        JSObject::define_property_or_element_ignore_attributes(
            object,
            DirectHandle::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        // No change in elements_kind => no map transition.
        check_eq_5!(object.map(), previous_map.deref(), c"object->map() == *previous_map");
        let _cmp = matches!(object.map().elements_kind(), ElementsKind::HOLEY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.property_array(), empty_property_array),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check_le!(
            1,
            *Ptr::to(&mut object.elements().length()).value_move(),
            c"1u <= object->elements()->length().value()"
        );
        // Adding more consecutive elements without a change in the backing store.
        let non_dict_backing_store_limit: u32 = 100;
        for i in 1..non_dict_backing_store_limit {
            name = TestWithIsolate::make_name(self, Ptr::new(rt::EMPTY.as_ptr()), i as i32);
            JSObject::define_property_or_element_ignore_attributes(
                object,
                DirectHandle::from_direct_handle(name),
                value,
                NONE,
            )
            .check();
        }
        // No change in elements_kind => no map transition.
        check_eq_5!(object.map(), previous_map.deref(), c"object->map() == *previous_map");
        let _cmp = matches!(object.map().elements_kind(), ElementsKind::HOLEY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.property_array(), empty_property_array),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check_le!(
            non_dict_backing_store_limit,
            *Ptr::to(&mut object.elements().length()).value_move(),
            c"non_dict_backing_store_limit <= object->elements()->length().value()"
        );
        // Adding an element at an very large index causes a change to
        // DICTIONARY_ELEMENTS.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"100000000".p()));
        JSObject::define_property_or_element_ignore_attributes(
            object,
            DirectHandle::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        // Change in elements_kind => map transition.
        check_ne_2!(object.map(), previous_map.deref(), c"object->map() != *previous_map");
        let _cmp = matches!(object.map().elements_kind(), ElementsKind::DICTIONARY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"DICTIONARY_ELEMENTS == object->map()->elements_kind()");
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), object.property_array(), empty_property_array),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check_le!(
            non_dict_backing_store_limit,
            *Ptr::to(&mut object.elements().length()).value_move(),
            c"non_dict_backing_store_limit <= object->elements()->length().value()"
        );
    }
}

pub static ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_ELEMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_object_adding_elements_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_ELEMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSObjectAddingElements".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 174)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 174), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 174), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestJSObjectAddingElementsTest>(TestFactoryImpl::<ElementsKindTestJSObjectAddingElementsTest>::new_elements_kind_test_js_object_adding_elements_test())).0).release().cast())
    };
}

impl ElementsKindTestJSObjectAddingElementsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_ELEMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSObjectAddingElementsTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestJSObjectAddingElementsTest),
    pub delete: unsafe fn(*mut ElementsKindTestJSObjectAddingElementsTest),
    pub set_up: unsafe fn(*mut ElementsKindTestJSObjectAddingElementsTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestJSObjectAddingElementsTest),
    pub test_body: unsafe fn(*mut ElementsKindTestJSObjectAddingElementsTest),
    pub setup: unsafe fn(*mut ElementsKindTestJSObjectAddingElementsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_ELEMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestJSObjectAddingElementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestJSObjectAddingElementsTestVtable {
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
pub struct ElementsKindTestJSArrayAddingPropertiesTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestJSArrayAddingPropertiesTest, base: TestWithContext);

impl ElementsKindTestJSArrayAddingPropertiesTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let empty_fixed_array = factory.empty_fixed_array();
        let empty_property_array = factory.empty_property_array();
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(self),
        );
        let array = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_elements_kind(
            ElementsKind::PACKED_SMI_ELEMENTS,
            0,
            0,
            ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            AllocationType::Young,
        ));
        let previous_map = <DirectHandle<Map>>::with_object(array.map(), TestWithIsolate::i_isolate(self));
        let _cmp = matches!(previous_map.elements_kind(), ElementsKind::PACKED_SMI_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == previous_map->elements_kind()");
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), array.property_array(), empty_property_array),
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), array.elements(), empty_fixed_array),
            c"EQUALS(i_isolate(), array->elements(), empty_fixed_array)"
        );
        check_eq!(0, Smi::to_int(array.length().base), c"0 == Smi::ToInt(array->length())");
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        let name = TestWithIsolate::make_name(self, c"property".p(), 0);
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        // No change in elements_kind but added property => new map.
        check_ne_2!(array.map(), previous_map.deref(), c"array->map() != *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::PACKED_SMI_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == array->map()->elements_kind()");
        check_le!(
            1,
            *Ptr::to(&mut array.property_array().length()).value_move(),
            c"1u <= array->property_array()->length().value()"
        );
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), array.elements(), empty_fixed_array),
            c"EQUALS(i_isolate(), array->elements(), empty_fixed_array)"
        );
        check_eq!(0, Smi::to_int(array.length().base), c"0 == Smi::ToInt(array->length())");
    }
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_array_adding_properties_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSArrayAddingProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 226)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 226), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 226), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestJSArrayAddingPropertiesTest>(TestFactoryImpl::<ElementsKindTestJSArrayAddingPropertiesTest>::new_elements_kind_test_js_array_adding_properties_test())).0).release().cast())
    };
}

impl ElementsKindTestJSArrayAddingPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSArrayAddingPropertiesTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestJSArrayAddingPropertiesTest),
    pub delete: unsafe fn(*mut ElementsKindTestJSArrayAddingPropertiesTest),
    pub set_up: unsafe fn(*mut ElementsKindTestJSArrayAddingPropertiesTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestJSArrayAddingPropertiesTest),
    pub test_body: unsafe fn(*mut ElementsKindTestJSArrayAddingPropertiesTest),
    pub setup: unsafe fn(*mut ElementsKindTestJSArrayAddingPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestJSArrayAddingPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestJSArrayAddingPropertiesTestVtable {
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
pub struct ElementsKindTestJSArrayAddingElementsTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestJSArrayAddingElementsTest, base: TestWithContext);

impl ElementsKindTestJSArrayAddingElementsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let empty_fixed_array = factory.empty_fixed_array();
        let empty_property_array = factory.empty_property_array();
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(self),
        );
        let array = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_elements_kind(
            ElementsKind::PACKED_SMI_ELEMENTS,
            0,
            0,
            ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            AllocationType::Young,
        ));
        let previous_map = <DirectHandle<Map>>::with_object(array.map(), TestWithIsolate::i_isolate(self));
        let _cmp = matches!(previous_map.elements_kind(), ElementsKind::PACKED_SMI_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == previous_map->elements_kind()");
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), array.property_array(), empty_property_array),
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), array.elements(), empty_fixed_array),
            c"EQUALS(i_isolate(), array->elements(), empty_fixed_array)"
        );
        check_eq!(0, Smi::to_int(array.length().base), c"0 == Smi::ToInt(array->length())");
        // Adding an indexed element initializes the elements array.
        let mut name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        // No change in elements_kind => no map transition.
        check_eq_5!(array.map(), previous_map.deref(), c"array->map() == *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::PACKED_SMI_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == array->map()->elements_kind()");
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), array.property_array(), empty_property_array),
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        check_le!(
            1,
            *Ptr::to(&mut array.elements().length()).value_move(),
            c"1u <= array->elements()->length().value()"
        );
        check_eq!(1, Smi::to_int(array.length().base), c"1 == Smi::ToInt(array->length())");
        // Adding more consecutive elements without a change in the backing store.
        let non_dict_backing_store_limit: u32 = 100;
        for i in 1..non_dict_backing_store_limit {
            name = TestWithIsolate::make_name(self, Ptr::new(rt::EMPTY.as_ptr()), i as i32);
            JSObject::define_property_or_element_ignore_attributes(
                DirectHandle::from_direct_handle_js_array(array),
                DirectHandle::from_direct_handle(name),
                value,
                NONE,
            )
            .check();
        }
        // No change in elements_kind => no map transition.
        check_eq_5!(array.map(), previous_map.deref(), c"array->map() == *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::PACKED_SMI_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == array->map()->elements_kind()");
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), array.property_array(), empty_property_array),
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        check_le!(
            non_dict_backing_store_limit,
            *Ptr::to(&mut array.elements().length()).value_move(),
            c"non_dict_backing_store_limit <= array->elements()->length().value()"
        );
        check_eq!(
            non_dict_backing_store_limit,
            Smi::to_uint(array.length().base),
            c"non_dict_backing_store_limit == Smi::ToUInt(array->length())"
        );
        // Adding an element at an very large index causes a change to
        // DICTIONARY_ELEMENTS.
        let index: i32 = 100000000;
        name = TestWithIsolate::make_name(self, Ptr::new(rt::EMPTY.as_ptr()), index);
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        // Change in elements_kind => map transition.
        check_ne_2!(array.map(), previous_map.deref(), c"array->map() != *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::DICTIONARY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"DICTIONARY_ELEMENTS == array->map()->elements_kind()");
        check!(
            equals_tagged(TestWithIsolate::i_isolate(self), array.property_array(), empty_property_array),
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        check_le!(
            non_dict_backing_store_limit,
            *Ptr::to(&mut array.elements().length()).value_move(),
            c"non_dict_backing_store_limit <= array->elements()->length().value()"
        );
        check_le!(
            *Ptr::to(&mut array.elements().length()).value_move(),
            index as u32,
            c"array->elements()->length().value() <= static_cast<uint32_t>(index)"
        );
        check_eq!(index + 1, Smi::to_int(array.length().base), c"index + 1 == Smi::ToInt(array->length())");
    }
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_array_adding_elements_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSArrayAddingElements".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 255)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 255), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 255), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestJSArrayAddingElementsTest>(TestFactoryImpl::<ElementsKindTestJSArrayAddingElementsTest>::new_elements_kind_test_js_array_adding_elements_test())).0).release().cast())
    };
}

impl ElementsKindTestJSArrayAddingElementsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSArrayAddingElementsTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsTest),
    pub delete: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsTest),
    pub set_up: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsTest),
    pub test_body: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsTest),
    pub setup: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestJSArrayAddingElementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestJSArrayAddingElementsTestVtable {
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
pub struct ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest, base: TestWithContext);

impl ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let value_smi = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(self),
        );
        let value_string = DirectHandle::<Object, Handle<Object>>::from_handle_string(TestWithIsolate::make_string(
            self,
            c"value".p(),
        ));
        let value_double = DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(3.1415));
        let array = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_elements_kind(
            ElementsKind::PACKED_SMI_ELEMENTS,
            0,
            0,
            ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            AllocationType::Young,
        ));
        let mut previous_map = <DirectHandle<Map>>::with_object(array.map(), TestWithIsolate::i_isolate(self));
        let _cmp = matches!(previous_map.elements_kind(), ElementsKind::PACKED_SMI_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == previous_map->elements_kind()");
        check_eq!(0, Smi::to_int(array.length().base), c"0 == Smi::ToInt(array->length())");
        // `array[0] = smi_value` doesn't change the elements_kind.
        let mut name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        // no change in elements_kind => no map transition
        check_eq_5!(array.map(), previous_map.deref(), c"array->map() == *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::PACKED_SMI_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == array->map()->elements_kind()");
        check_eq!(1, Smi::to_int(array.length().base), c"1 == Smi::ToInt(array->length())");
        // `delete array[0]` does not alter length, but changes the elements_kind.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        check!(
            JSReceiver::delete_property_or_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(array),
                DirectHandle::from_direct_handle(name),
                LanguageMode::Sloppy
            )
            .from_maybe(Ptr::to(&mut false)),
            c"JSReceiver::DeletePropertyOrElement(i_isolate(), array, name) .FromMaybe(false)"
        );
        check_ne_2!(array.map(), previous_map.deref(), c"array->map() != *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::HOLEY_SMI_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_SMI_ELEMENTS == array->map()->elements_kind()");
        check_eq!(1, Smi::to_int(array.length().base), c"1 == Smi::ToInt(array->length())");
        previous_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(array.map(), TestWithIsolate::i_isolate(self));
        // Add a couple of elements again.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"1".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        check_eq_5!(array.map(), previous_map.deref(), c"array->map() == *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::HOLEY_SMI_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_SMI_ELEMENTS == array->map()->elements_kind()");
        check_eq!(2, Smi::to_int(array.length().base), c"2 == Smi::ToInt(array->length())");
        // Adding a string to the array changes from FAST_HOLEY_SMI to FAST_HOLEY.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_string,
            NONE,
        )
        .check();
        check_ne_2!(array.map(), previous_map.deref(), c"array->map() != *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::HOLEY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == array->map()->elements_kind()");
        check_eq!(2, Smi::to_int(array.length().base), c"2 == Smi::ToInt(array->length())");
        previous_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(array.map(), TestWithIsolate::i_isolate(self));
        // We don't transition back to FAST_SMI even if we remove the string.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        check_eq_5!(array.map(), previous_map.deref(), c"array->map() == *previous_map");
        // Adding a double doesn't change the map either.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_double,
            NONE,
        )
        .check();
        check_eq_5!(array.map(), previous_map.deref(), c"array->map() == *previous_map");
    }
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_SMI_ELEMENTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_array_adding_elements_generalizingi_fast_smi_elements_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_SMI_ELEMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSArrayAddingElementsGeneralizingiFastSmiElements".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 312)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 312), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 312), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest>(TestFactoryImpl::<ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest>::new_elements_kind_test_js_array_adding_elements_generalizingi_fast_smi_elements_test())).0).release().cast())
    };
}

impl ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_SMI_ELEMENTS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest),
    pub delete: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest),
    pub set_up: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest),
    pub test_body: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest),
    pub setup: unsafe fn(
        *mut ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_SMI_ELEMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTestVtable {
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
pub struct ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest, base: TestWithContext);

impl ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let value_smi = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(self),
        );
        let value_string = DirectHandle::<Object, Handle<Object>>::from_handle_string(TestWithIsolate::make_string(
            self,
            c"value".p(),
        ));
        let array = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_elements_kind(
            ElementsKind::PACKED_ELEMENTS,
            0,
            0,
            ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            AllocationType::Young,
        ));
        let mut previous_map = <DirectHandle<Map>>::with_object(array.map(), TestWithIsolate::i_isolate(self));
        let _cmp = matches!(previous_map.elements_kind(), ElementsKind::PACKED_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"PACKED_ELEMENTS == previous_map->elements_kind()");
        check_eq!(0, Smi::to_int(array.length().base), c"0 == Smi::ToInt(array->length())");
        // `array[0] = smi_value` doesn't change the elements_kind.
        let mut name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        // no change in elements_kind => no map transition
        check_eq_5!(array.map(), previous_map.deref(), c"array->map() == *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::PACKED_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"PACKED_ELEMENTS == array->map()->elements_kind()");
        check_eq!(1, Smi::to_int(array.length().base), c"1 == Smi::ToInt(array->length())");
        // `delete array[0]` does not alter length, but changes the elements_kind.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        check!(
            JSReceiver::delete_property_or_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(array),
                DirectHandle::from_direct_handle(name),
                LanguageMode::Sloppy
            )
            .from_maybe(Ptr::to(&mut false)),
            c"JSReceiver::DeletePropertyOrElement(i_isolate(), array, name) .FromMaybe(false)"
        );
        check_ne_2!(array.map(), previous_map.deref(), c"array->map() != *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::HOLEY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == array->map()->elements_kind()");
        check_eq!(1, Smi::to_int(array.length().base), c"1 == Smi::ToInt(array->length())");
        previous_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(array.map(), TestWithIsolate::i_isolate(self));
        // Add a couple of elements, elements_kind stays HOLEY.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_string,
            NONE,
        )
        .check();
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"1".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        check_eq_5!(array.map(), previous_map.deref(), c"array->map() == *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::HOLEY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == array->map()->elements_kind()");
        check_eq!(2, Smi::to_int(array.length().base), c"2 == Smi::ToInt(array->length())");
    }
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZING_FAST_ELEMENTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_array_adding_elements_generalizing_fast_elements_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZING_FAST_ELEMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSArrayAddingElementsGeneralizingFastElements".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 384)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 384), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 384), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest>(TestFactoryImpl::<ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest>::new_elements_kind_test_js_array_adding_elements_generalizing_fast_elements_test())).0).release().cast())
    };
}

impl ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZING_FAST_ELEMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest),
    pub delete: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest),
    pub set_up: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest),
    pub test_body: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest),
    pub setup: unsafe fn(
        *mut ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZING_FAST_ELEMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTestVtable {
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
pub struct ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest, base: TestWithContext);

impl ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let value_smi = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(self),
        );
        let value_string = DirectHandle::<Object, Handle<Object>>::from_handle_string(TestWithIsolate::make_string(
            self,
            c"value".p(),
        ));
        let value_double = DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(3.1415));
        let array = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_elements_kind(
            ElementsKind::PACKED_SMI_ELEMENTS,
            0,
            0,
            ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            AllocationType::Young,
        ));
        let mut previous_map = <DirectHandle<Map>>::with_object(array.map(), TestWithIsolate::i_isolate(self));
        // `array[0] = value_double` changes |elements_kind| to
        // PACKED_DOUBLE_ELEMENTS.
        let mut name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_double,
            NONE,
        )
        .check();
        check_ne_2!(array.map(), previous_map.deref(), c"array->map() != *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::PACKED_DOUBLE_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"PACKED_DOUBLE_ELEMENTS == array->map()->elements_kind()");
        check_eq!(1, Smi::to_int(array.length().base), c"1 == Smi::ToInt(array->length())");
        previous_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(array.map(), TestWithIsolate::i_isolate(self));
        // `array[1] = value_smi` doesn't alter the |elements_kind|.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"1".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        check_eq_5!(array.map(), previous_map.deref(), c"array->map() == *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::PACKED_DOUBLE_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"PACKED_DOUBLE_ELEMENTS == array->map()->elements_kind()");
        check_eq!(2, Smi::to_int(array.length().base), c"2 == Smi::ToInt(array->length())");
        // `delete array[0]` does not alter length, but changes the elements_kind.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        check!(
            JSReceiver::delete_property_or_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(array),
                DirectHandle::from_direct_handle(name),
                LanguageMode::Sloppy
            )
            .from_maybe(Ptr::to(&mut false)),
            c"JSReceiver::DeletePropertyOrElement(i_isolate(), array, name) .FromMaybe(false)"
        );
        check_ne_2!(array.map(), previous_map.deref(), c"array->map() != *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::HOLEY_DOUBLE_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_DOUBLE_ELEMENTS == array->map()->elements_kind()");
        check_eq!(2, Smi::to_int(array.length().base), c"2 == Smi::ToInt(array->length())");
        previous_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(array.map(), TestWithIsolate::i_isolate(self));
        // Filling the hole `array[0] = value_smi` again doesn't transition back.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_double,
            NONE,
        )
        .check();
        check_eq_5!(array.map(), previous_map.deref(), c"array->map() == *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::HOLEY_DOUBLE_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_DOUBLE_ELEMENTS == array->map()->elements_kind()");
        check_eq!(2, Smi::to_int(array.length().base), c"2 == Smi::ToInt(array->length())");
        // Adding a string to the array changes to elements_kind PACKED_ELEMENTS.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"1".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_string,
            NONE,
        )
        .check();
        check_ne_2!(array.map(), previous_map.deref(), c"array->map() != *previous_map");
        let _cmp = matches!(array.map().elements_kind(), ElementsKind::HOLEY_ELEMENTS);
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == array->map()->elements_kind()");
        check_eq!(2, Smi::to_int(array.length().base), c"2 == Smi::ToInt(array->length())");
        previous_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(array.map(), TestWithIsolate::i_isolate(self));
        // Adding a double doesn't change the map.
        name = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"0".p()));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_direct_handle_js_array(array),
            DirectHandle::from_direct_handle(name),
            value_double,
            NONE,
        )
        .check();
        check_eq_5!(array.map(), previous_map.deref(), c"array->map() == *previous_map");
    }
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_DOUBLE_ELEMENTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_array_adding_elements_generalizingi_fast_double_elements_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_DOUBLE_ELEMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSArrayAddingElementsGeneralizingiFastDoubleElements".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 431)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 431), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 431), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest>(TestFactoryImpl::<ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest>::new_elements_kind_test_js_array_adding_elements_generalizingi_fast_double_elements_test())).0).release().cast())
    };
}

impl ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_DOUBLE_ELEMENTS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest),
    pub delete: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest),
    pub set_up: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest),
    pub test_body: unsafe fn(*mut ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest),
    pub setup: unsafe fn(
        *mut ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_DOUBLE_ELEMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTestVtable {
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
pub struct ElementsKindTestIsHoleyElementsKindForReadTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestIsHoleyElementsKindForReadTest, base: TestWithContext);

impl ElementsKindTestIsHoleyElementsKindForReadTest {
    pub unsafe fn test_body(&self) {
        let mut i: i32 = 0;
        while i <= ElementsKind::LAST_ELEMENTS_KIND as i32 {
            let kind = ElementsKind::from_raw(i as u8);
            check_eq!(
                elements_kind_is_holey_elements_kind_for_read(kind),
                is_holey_elements_kind_for_read(kind),
                c"ElementsKindIsHoleyElementsKindForRead(kind) == IsHoleyElementsKindForRead(kind)"
            );
            i += 1;
        }
    }
}

pub static ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_FOR_READ_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_is_holey_elements_kind_for_read_test_test_info() {
    *ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_FOR_READ_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsHoleyElementsKindForRead".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 500)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 500), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 500), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestIsHoleyElementsKindForReadTest>(TestFactoryImpl::<ElementsKindTestIsHoleyElementsKindForReadTest>::new_elements_kind_test_is_holey_elements_kind_for_read_test())).0).release().cast())
    };
}

impl ElementsKindTestIsHoleyElementsKindForReadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_FOR_READ_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestIsHoleyElementsKindForReadTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestIsHoleyElementsKindForReadTest),
    pub delete: unsafe fn(*mut ElementsKindTestIsHoleyElementsKindForReadTest),
    pub set_up: unsafe fn(*mut ElementsKindTestIsHoleyElementsKindForReadTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestIsHoleyElementsKindForReadTest),
    pub test_body: unsafe fn(*mut ElementsKindTestIsHoleyElementsKindForReadTest),
    pub setup: unsafe fn(*mut ElementsKindTestIsHoleyElementsKindForReadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_FOR_READ_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestIsHoleyElementsKindForReadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestIsHoleyElementsKindForReadTestVtable {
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
pub struct ElementsKindTestIsHoleyElementsKindTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestIsHoleyElementsKindTest, base: TestWithContext);

impl ElementsKindTestIsHoleyElementsKindTest {
    pub unsafe fn test_body(&self) {
        let mut i: i32 = 0;
        while i <= ElementsKind::LAST_ELEMENTS_KIND as i32 {
            let kind = ElementsKind::from_raw(i as u8);
            check_eq!(
                elements_kind_is_holey_elements_kind(kind),
                is_holey_elements_kind(kind),
                c"ElementsKindIsHoleyElementsKind(kind) == IsHoleyElementsKind(kind)"
            );
            i += 1;
        }
    }
}

pub static ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_is_holey_elements_kind_test_test_info() {
    *ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsHoleyElementsKind".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 508)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 508), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 508), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestIsHoleyElementsKindTest>(TestFactoryImpl::<ElementsKindTestIsHoleyElementsKindTest>::new_elements_kind_test_is_holey_elements_kind_test())).0).release().cast())
    };
}

impl ElementsKindTestIsHoleyElementsKindTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestIsHoleyElementsKindTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestIsHoleyElementsKindTest),
    pub delete: unsafe fn(*mut ElementsKindTestIsHoleyElementsKindTest),
    pub set_up: unsafe fn(*mut ElementsKindTestIsHoleyElementsKindTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestIsHoleyElementsKindTest),
    pub test_body: unsafe fn(*mut ElementsKindTestIsHoleyElementsKindTest),
    pub setup: unsafe fn(*mut ElementsKindTestIsHoleyElementsKindTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestIsHoleyElementsKindTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestIsHoleyElementsKindTestVtable {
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
pub struct ElementsKindTestIsFastPackedElementsKindTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestIsFastPackedElementsKindTest, base: TestWithContext);

impl ElementsKindTestIsFastPackedElementsKindTest {
    pub unsafe fn test_body(&self) {
        let mut i: i32 = 0;
        while i <= ElementsKind::LAST_ELEMENTS_KIND as i32 {
            let kind = ElementsKind::from_raw(i as u8);
            check_eq!(
                elements_kind_is_fast_packed_elements_kind(kind),
                is_fast_packed_elements_kind(kind),
                c"ElementsKindIsFastPackedElementsKind(kind) == IsFastPackedElementsKind(kind)"
            );
            i += 1;
        }
    }
}

pub static ELEMENTS_KIND_TEST_IS_FAST_PACKED_ELEMENTS_KIND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_is_fast_packed_elements_kind_test_test_info() {
    *ELEMENTS_KIND_TEST_IS_FAST_PACKED_ELEMENTS_KIND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsFastPackedElementsKind".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 515)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 515), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 515), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestIsFastPackedElementsKindTest>(TestFactoryImpl::<ElementsKindTestIsFastPackedElementsKindTest>::new_elements_kind_test_is_fast_packed_elements_kind_test())).0).release().cast())
    };
}

impl ElementsKindTestIsFastPackedElementsKindTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ELEMENTS_KIND_TEST_IS_FAST_PACKED_ELEMENTS_KIND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestIsFastPackedElementsKindTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestIsFastPackedElementsKindTest),
    pub delete: unsafe fn(*mut ElementsKindTestIsFastPackedElementsKindTest),
    pub set_up: unsafe fn(*mut ElementsKindTestIsFastPackedElementsKindTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestIsFastPackedElementsKindTest),
    pub test_body: unsafe fn(*mut ElementsKindTestIsFastPackedElementsKindTest),
    pub setup: unsafe fn(*mut ElementsKindTestIsFastPackedElementsKindTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_IS_FAST_PACKED_ELEMENTS_KIND_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestIsFastPackedElementsKindTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestIsFastPackedElementsKindTestVtable {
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
pub struct ElementsKindTestJSArraySetLengthDictionaryElementsTest {
    pub base: TestWithContext,
}

rt::derives!(ElementsKindTestJSArraySetLengthDictionaryElementsTest, base: TestWithContext);

impl ElementsKindTestJSArraySetLengthDictionaryElementsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let name = <DirectHandle<String>>::from_handle(
            TestWithIsolate::i_isolate(self).factory().internalize_utf8_string(string_view::of(c"Array")),
        );
        let array = <DirectHandle<JSArray>>::from_handle(
            TestWithIsolate::i_isolate(self).factory().new_js_array_elements_kind(
                ElementsKind::PACKED_SMI_ELEMENTS,
                0,
                0,
                ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
                AllocationType::Young,
            ),
        );
        // Set array length to 0.
        JSArray::set_length_isolate(TestWithIsolate::i_isolate(self), array, 0);
        expect_eq!(Ptr::to(&mut Smi::zero()), Ptr::to(&mut array.length()), TaggedSmi, TaggedUnion<Number, TaggedObject>, c"Smi::zero()", c"array->length()", c"../../test/unittests/objects/elements-kind-unittest.cc", 532);
        expect_true!(
            array.has_smi_or_object_elements(),
            c"../../test/unittests/objects/elements-kind-unittest.cc",
            c"array->HasSmiOrObjectElements()",
            533
        );
        // array[0] = name.
        Object::set_element(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_array(array),
            0,
            DirectHandle::from_direct_handle(name),
            ShouldThrow::DontThrow,
        )
        .check();
        expect_eq!(Ptr::to(&mut Smi::from_int(1)), Ptr::to(&mut array.length()), TaggedSmi, TaggedUnion<Number, TaggedObject>, c"Smi::FromInt(1)", c"array->length()", c"../../test/unittests/objects/elements-kind-unittest.cc", 538);
        let mut element = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_element(TestWithIsolate::i_isolate(self), DirectHandle::from_direct_handle_js_array(array), 0)
                .to_handle_checked_2(),
        );
        expect_eq!(
            Ptr::to(&mut element.deref_object()),
            Ptr::to(&mut name.deref()),
            TaggedObject,
            Tagged<String>,
            c"*element",
            c"*name",
            c"../../test/unittests/objects/elements-kind-unittest.cc",
            541
        );
        // Set array length with large value exceeding Smi range.
        let large_length = Smi::MAX_VALUE as u32 + 1;
        JSArray::set_length_isolate(TestWithIsolate::i_isolate(self), array, large_length);
        let mut int_length: u32 = 0;
        expect_true!(
            Object::to_array_index(array.length().base, int_length.p()),
            c"../../test/unittests/objects/elements-kind-unittest.cc",
            c"Object::ToArrayIndex(array->length(), &int_length)",
            548
        );
        expect_eq_3!(
            large_length.p(),
            int_length.p(),
            c"large_length",
            c"int_length",
            c"../../test/unittests/objects/elements-kind-unittest.cc",
            549
        );
        expect_true!(
            array.has_dictionary_elements(),
            c"../../test/unittests/objects/elements-kind-unittest.cc",
            c"array->HasDictionaryElements()",
            550
        );
        // array[length] = name.
        Object::set_element(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_array(array),
            int_length,
            DirectHandle::from_direct_handle(name),
            ShouldThrow::DontThrow,
        )
        .check();
        let mut new_int_length: u32 = 0;
        expect_true!(
            Object::to_array_index(array.length().base, new_int_length.p()),
            c"../../test/unittests/objects/elements-kind-unittest.cc",
            c"Object::ToArrayIndex(array->length(), &new_int_length)",
            557
        );
        expect_eq_3!(
            Ptr::to(&mut int_length.wrapping_add(1)),
            new_int_length.p(),
            c"int_length + 1",
            c"new_int_length",
            c"../../test/unittests/objects/elements-kind-unittest.cc",
            558
        );
        element = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_element(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_array(array),
                int_length,
            )
            .to_handle_checked_2(),
        );
        expect_eq!(
            Ptr::to(&mut element.deref_object()),
            Ptr::to(&mut name.deref()),
            TaggedObject,
            Tagged<String>,
            c"*element",
            c"*name",
            c"../../test/unittests/objects/elements-kind-unittest.cc",
            561
        );
        element = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_element(TestWithIsolate::i_isolate(self), DirectHandle::from_direct_handle_js_array(array), 0)
                .to_handle_checked_2(),
        );
        expect_eq_2!(
            Ptr::to(&mut element.deref_object()),
            Ptr::to(&mut name.deref()),
            TaggedObject,
            Tagged<String>,
            c"*element",
            c"*name",
            c"../../test/unittests/objects/elements-kind-unittest.cc",
            563
        );
    }
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_SET_LENGTH_DICTIONARY_ELEMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_array_set_length_dictionary_elements_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_ARRAY_SET_LENGTH_DICTIONARY_ELEMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ElementsKindTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSArraySetLengthDictionaryElements".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 523)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 523), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".p(), 523), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrElementsKindTestJSArraySetLengthDictionaryElementsTest>(TestFactoryImpl::<ElementsKindTestJSArraySetLengthDictionaryElementsTest>::new_elements_kind_test_js_array_set_length_dictionary_elements_test())).0).release().cast())
    };
}

impl ElementsKindTestJSArraySetLengthDictionaryElementsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ELEMENTS_KIND_TEST_JS_ARRAY_SET_LENGTH_DICTIONARY_ELEMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSArraySetLengthDictionaryElementsTestVtable {
    pub destroy: unsafe fn(*mut ElementsKindTestJSArraySetLengthDictionaryElementsTest),
    pub delete: unsafe fn(*mut ElementsKindTestJSArraySetLengthDictionaryElementsTest),
    pub set_up: unsafe fn(*mut ElementsKindTestJSArraySetLengthDictionaryElementsTest),
    pub tear_down: unsafe fn(*mut ElementsKindTestJSArraySetLengthDictionaryElementsTest),
    pub test_body: unsafe fn(*mut ElementsKindTestJSArraySetLengthDictionaryElementsTest),
    pub setup:
        unsafe fn(*mut ElementsKindTestJSArraySetLengthDictionaryElementsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_SET_LENGTH_DICTIONARY_ELEMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ElementsKindTestJSArraySetLengthDictionaryElementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsKindTestJSArraySetLengthDictionaryElementsTestVtable {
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
