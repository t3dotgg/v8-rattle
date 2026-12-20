// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/elements-kind-unittest.cc

use crate::include::v8_local_handle::HandleScope;
use crate::include::v8_maybe::Maybe;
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
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_4, check_le_3, check_ne_3, cmp_eq_impl_i32, cmp_eq_impl_tagged, v8_fatal,
};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    AllocationType, LanguageMode, NewJSObjectType, SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2, ShouldThrow,
};
use crate::src::copies::base::logging::cmp_eq_impl_elements_kind;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::heap::factory::{ArrayStorageAllocationMode, Factory};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_byte_size, elements_kind_to_shift_size, is_fast_packed_elements_kind,
    is_holey_elements_kind, is_holey_elements_kind_for_read,
};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::NONE;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::union::{JSAny, Number};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

//
// Helper functions.

pub unsafe fn equals<T: Copy, M: Copy>(isolate: *mut Isolate, left: DirectHandle<T>, right: Handle<M>) -> bool {
    if left.deref().base.base.eq(right.deref().base.base) {
        return true;
    }
    Maybe::<bool>::from_just_move(&mut Object::equals(
        isolate,
        cast::<DirectHandle<T>, DirectHandle<Object>, Object, T>(left),
        DirectHandle::<Object>::from_handle(cast::<Handle<M>, Handle<Object>, Object, M>(right)),
    ))
}

pub unsafe fn equals_tagged<T: Copy, M: Copy>(isolate: *mut Isolate, left: Tagged<T>, right: Handle<M>) -> bool {
    equals::<T, M>(isolate, direct_handle_tagged::<Tagged<T>, T>(left, isolate), right)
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

impl ElementsKindTestSystemPointerElementsKindTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp = cmp_eq_impl_i32(
            elements_kind_to_shift_size(ElementsKind::SYSTEM_POINTER_ELEMENTS),
            SYSTEM_POINTER_SIZE_LOG2,
        );
        rt::check!(_cmp, v8_fatal, c"ElementsKindToShiftSize(SYSTEM_POINTER_ELEMENTS) == kSystemPointerSizeLog2");
        let _cmp =
            cmp_eq_impl_i32(elements_kind_to_byte_size(ElementsKind::SYSTEM_POINTER_ELEMENTS), SYSTEM_POINTER_SIZE);
        rt::check!(_cmp, v8_fatal, c"ElementsKindToByteSize(SYSTEM_POINTER_ELEMENTS) == kSystemPointerSize");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SystemPointerElementsKind".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 96)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 96), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 96), UniquePtrElementsKindTestSystemPointerElementsKindTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ElementsKindTestSystemPointerElementsKindTest>, UniquePtrElementsKindTestSystemPointerElementsKindTest>(TestFactoryImpl::<ElementsKindTestSystemPointerElementsKindTest>::new_elements_kind_test_system_pointer_elements_kind_test())).0) as *mut TestFactoryBase)
    };
}

impl ElementsKindTestSystemPointerElementsKindTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ELEMENTS_KIND_TEST_SYSTEM_POINTER_ELEMENTS_KIND_TEST_VTABLE);
        //
        // Tests
        //
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestSystemPointerElementsKindTestVtable {
        destroy: ElementsKindTestSystemPointerElementsKindTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestSystemPointerElementsKindTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestSystemPointerElementsKindTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSObjectAddingPropertiesTest {
    pub base: TestWithContext,
}

impl ElementsKindTestJSObjectAddingPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let empty_fixed_array = FactoryBase::<Factory>::empty_fixed_array(factory as *mut FactoryBase<Factory>);
        let empty_property_array =
            FactoryBase::<Factory>::empty_property_array::<Isolate>(factory as *mut FactoryBase<Factory>);
        let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
        ));
        let value = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let previous_map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            Map::elements_kind(previous_map.arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == previous_map->elements_kind()");
        check!(
            equals_tagged::<PropertyArray, PropertyArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSReceiver::property_array(object.arrow().arrow().arrow() as *const JSReceiver),
                empty_property_array
            ),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check!(
            equals_tagged::<FixedArrayBase, FixedArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSObject::elements(object.arrow().arrow().arrow()),
                empty_fixed_array
            ),
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        let name = TestWithIsolate::make_name(this as *mut TestWithIsolate, c"property".as_ptr(), 0);
        JSObject::define_property_or_element_ignore_attributes(
            object,
            DirectHandle::<Name>::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        check_ne_3!(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
            c"object->map() != *previous_map"
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            Map::elements_kind(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        check_le_3!(
            1,
            *SafeHeapObjectSize::value_move(&mut PropertyArray::length(
                JSReceiver::property_array(object.arrow().arrow().arrow() as *const JSReceiver).arrow()
            )),
            c"1u <= object->property_array()->length().value()"
        );
        check!(
            equals_tagged::<FixedArrayBase, FixedArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSObject::elements(object.arrow().arrow().arrow()),
                empty_fixed_array
            ),
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
    }
}

pub static ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_object_adding_properties_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_PROPERTIES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JSObjectAddingProperties".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 102)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 102), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 102), UniquePtrElementsKindTestJSObjectAddingPropertiesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ElementsKindTestJSObjectAddingPropertiesTest>, UniquePtrElementsKindTestJSObjectAddingPropertiesTest>(TestFactoryImpl::<ElementsKindTestJSObjectAddingPropertiesTest>::new_elements_kind_test_js_object_adding_properties_test())).0) as *mut TestFactoryBase)
    };
}

impl ElementsKindTestJSObjectAddingPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_PROPERTIES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestJSObjectAddingPropertiesTestVtable {
        destroy: ElementsKindTestJSObjectAddingPropertiesTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestJSObjectAddingPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestJSObjectAddingPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSObjectInObjectAddingPropertiesTest {
    pub base: TestWithContext,
}

impl ElementsKindTestJSObjectInObjectAddingPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let empty_fixed_array = FactoryBase::<Factory>::empty_fixed_array(factory as *mut FactoryBase<Factory>);
        let empty_property_array =
            FactoryBase::<Factory>::empty_property_array::<Isolate>(factory as *mut FactoryBase<Factory>);
        let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
        ));
        let nof_inobject_properties: i32 = 10;
        // Force in object properties by changing the expected_nof_properties
        // (we always reserve 8 inobject properties slack on top).
        SharedFunctionInfo::set_expected_nof_properties(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
            (nof_inobject_properties - 8) as u8,
        );
        let value = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let previous_map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            Map::elements_kind(previous_map.arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == previous_map->elements_kind()");
        check!(
            equals_tagged::<PropertyArray, PropertyArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSReceiver::property_array(object.arrow().arrow().arrow() as *const JSReceiver),
                empty_property_array
            ),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check!(
            equals_tagged::<FixedArrayBase, FixedArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSObject::elements(object.arrow().arrow().arrow()),
                empty_fixed_array
            ),
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
        // We have reserved space for in-object properties, hence adding up to
        // |nof_inobject_properties| will not create a property store.
        for i in 0..nof_inobject_properties {
            let name = TestWithIsolate::make_name(this as *mut TestWithIsolate, c"property".as_ptr(), i);
            JSObject::define_property_or_element_ignore_attributes(
                object,
                DirectHandle::<Name>::from_direct_handle(name),
                value,
                NONE,
            )
            .check();
        }
        check_ne_3!(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
            c"object->map() != *previous_map"
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            Map::elements_kind(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        check!(
            equals_tagged::<PropertyArray, PropertyArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSReceiver::property_array(object.arrow().arrow().arrow() as *const JSReceiver),
                empty_property_array
            ),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check!(
            equals_tagged::<FixedArrayBase, FixedArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSObject::elements(object.arrow().arrow().arrow()),
                empty_fixed_array
            ),
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
        // Adding one more property will not fit in the in-object properties, thus
        // creating a property store.
        let index = nof_inobject_properties + 1;
        let name = TestWithIsolate::make_name(this as *mut TestWithIsolate, c"property".as_ptr(), index);
        JSObject::define_property_or_element_ignore_attributes(
            object,
            DirectHandle::<Name>::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        check_ne_3!(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
            c"object->map() != *previous_map"
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            Map::elements_kind(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        // There must be at least 1 element in the properties store.
        check_le_3!(
            1,
            *SafeHeapObjectSize::value_move(&mut PropertyArray::length(
                JSReceiver::property_array(object.arrow().arrow().arrow() as *const JSReceiver).arrow()
            )),
            c"1u <= object->property_array()->length().value()"
        );
        check!(
            equals_tagged::<FixedArrayBase, FixedArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSObject::elements(object.arrow().arrow().arrow()),
                empty_fixed_array
            ),
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
    }
}

pub static ELEMENTS_KIND_TEST_JS_OBJECT_IN_OBJECT_ADDING_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_object_in_object_adding_properties_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_OBJECT_IN_OBJECT_ADDING_PROPERTIES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"JSObjectInObjectAddingProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                129,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrElementsKindTestJSObjectInObjectAddingPropertiesTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ElementsKindTestJSObjectInObjectAddingPropertiesTest>,
                    UniquePtrElementsKindTestJSObjectInObjectAddingPropertiesTest,
                >(TestFactoryImpl::<
                    ElementsKindTestJSObjectInObjectAddingPropertiesTest,
                >::new_elements_kind_test_js_object_in_object_adding_properties_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTestJSObjectInObjectAddingPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ELEMENTS_KIND_TEST_JS_OBJECT_IN_OBJECT_ADDING_PROPERTIES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestJSObjectInObjectAddingPropertiesTestVtable {
        destroy: ElementsKindTestJSObjectInObjectAddingPropertiesTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestJSObjectInObjectAddingPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestJSObjectInObjectAddingPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSObjectAddingElementsTest {
    pub base: TestWithContext,
}

impl ElementsKindTestJSObjectAddingElementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let empty_fixed_array = FactoryBase::<Factory>::empty_fixed_array(factory as *mut FactoryBase<Factory>);
        let empty_property_array =
            FactoryBase::<Factory>::empty_property_array::<Isolate>(factory as *mut FactoryBase<Factory>);
        let function = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
        ));
        let value = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            function,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let previous_map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            Map::elements_kind(previous_map.arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == previous_map->elements_kind()");
        check!(
            equals_tagged::<PropertyArray, PropertyArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSReceiver::property_array(object.arrow().arrow().arrow() as *const JSReceiver),
                empty_property_array
            ),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check!(
            equals_tagged::<FixedArrayBase, FixedArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSObject::elements(object.arrow().arrow().arrow()),
                empty_fixed_array
            ),
            c"EQUALS(i_isolate(), object->elements(), empty_fixed_array)"
        );
        // Adding an indexed element initializes the elements array.
        let mut name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            object,
            DirectHandle::<Name>::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        // No change in elements_kind => no map transition.
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"object->map() == *previous_map");
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            Map::elements_kind(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        check!(
            equals_tagged::<PropertyArray, PropertyArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSReceiver::property_array(object.arrow().arrow().arrow() as *const JSReceiver),
                empty_property_array
            ),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check_le_3!(
            1,
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
                JSObject::elements(object.arrow().arrow().arrow()).arrow()
            )),
            c"1u <= object->elements()->length().value()"
        );
        // Adding more consecutive elements without a change in the backing store.
        let non_dict_backing_store_limit: u32 = 100;
        for i in 1..non_dict_backing_store_limit {
            name = TestWithIsolate::make_name(this as *mut TestWithIsolate, rt::EMPTY.as_ptr(), i as i32);
            JSObject::define_property_or_element_ignore_attributes(
                object,
                DirectHandle::<Name>::from_direct_handle(name),
                value,
                NONE,
            )
            .check();
        }
        // No change in elements_kind => no map transition.
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"object->map() == *previous_map");
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            Map::elements_kind(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == object->map()->elements_kind()");
        check!(
            equals_tagged::<PropertyArray, PropertyArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSReceiver::property_array(object.arrow().arrow().arrow() as *const JSReceiver),
                empty_property_array
            ),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check_le_3!(
            non_dict_backing_store_limit,
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
                JSObject::elements(object.arrow().arrow().arrow()).arrow()
            )),
            c"non_dict_backing_store_limit <= object->elements()->length().value()"
        );
        // Adding an element at an very large index causes a change to
        // DICTIONARY_ELEMENTS.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"100000000".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            object,
            DirectHandle::<Name>::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        // Change in elements_kind => map transition.
        check_ne_3!(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
            c"object->map() != *previous_map"
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::DICTIONARY_ELEMENTS,
            Map::elements_kind(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"DICTIONARY_ELEMENTS == object->map()->elements_kind()");
        check!(
            equals_tagged::<PropertyArray, PropertyArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSReceiver::property_array(object.arrow().arrow().arrow() as *const JSReceiver),
                empty_property_array
            ),
            c"EQUALS(i_isolate(), object->property_array(), empty_property_array)"
        );
        check_le_3!(
            non_dict_backing_store_limit,
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
                JSObject::elements(object.arrow().arrow().arrow()).arrow()
            )),
            c"non_dict_backing_store_limit <= object->elements()->length().value()"
        );
    }
}

pub static ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_ELEMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_object_adding_elements_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_ELEMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JSObjectAddingElements".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 174)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 174), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 174), UniquePtrElementsKindTestJSObjectAddingElementsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ElementsKindTestJSObjectAddingElementsTest>, UniquePtrElementsKindTestJSObjectAddingElementsTest>(TestFactoryImpl::<ElementsKindTestJSObjectAddingElementsTest>::new_elements_kind_test_js_object_adding_elements_test())).0) as *mut TestFactoryBase)
    };
}

impl ElementsKindTestJSObjectAddingElementsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ELEMENTS_KIND_TEST_JS_OBJECT_ADDING_ELEMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestJSObjectAddingElementsTestVtable {
        destroy: ElementsKindTestJSObjectAddingElementsTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestJSObjectAddingElementsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestJSObjectAddingElementsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSArrayAddingPropertiesTest {
    pub base: TestWithContext,
}

impl ElementsKindTestJSArrayAddingPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let empty_fixed_array = FactoryBase::<Factory>::empty_fixed_array(factory as *mut FactoryBase<Factory>);
        let empty_property_array =
            FactoryBase::<Factory>::empty_property_array::<Isolate>(factory as *mut FactoryBase<Factory>);
        let value = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_elements_kind(
            factory,
            ElementsKind::PACKED_SMI_ELEMENTS,
            0,
            0,
            ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            AllocationType::Young,
        ));
        let previous_map = DirectHandle::<Map>::with_object(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::PACKED_SMI_ELEMENTS,
            Map::elements_kind(previous_map.arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == previous_map->elements_kind()");
        check!(
            equals_tagged::<PropertyArray, PropertyArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSReceiver::property_array(array.arrow().arrow().arrow() as *const JSReceiver),
                empty_property_array
            ),
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        check!(
            equals_tagged::<FixedArrayBase, FixedArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
                empty_fixed_array
            ),
            c"EQUALS(i_isolate(), array->elements(), empty_fixed_array)"
        );
        check_eq!(
            0,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"0 == Smi::ToInt(array->length())"
        );
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        let name = TestWithIsolate::make_name(this as *mut TestWithIsolate, c"property".as_ptr(), 0);
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        // No change in elements_kind but added property => new map.
        check_ne_3!(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
            c"array->map() != *previous_map"
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::PACKED_SMI_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == array->map()->elements_kind()");
        check_le_3!(
            1,
            *SafeHeapObjectSize::value_move(&mut PropertyArray::length(
                JSReceiver::property_array(array.arrow().arrow().arrow() as *const JSReceiver).arrow()
            )),
            c"1u <= array->property_array()->length().value()"
        );
        check!(
            equals_tagged::<FixedArrayBase, FixedArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
                empty_fixed_array
            ),
            c"EQUALS(i_isolate(), array->elements(), empty_fixed_array)"
        );
        check_eq!(
            0,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"0 == Smi::ToInt(array->length())"
        );
    }
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_array_adding_properties_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_PROPERTIES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JSArrayAddingProperties".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 226)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 226), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 226), UniquePtrElementsKindTestJSArrayAddingPropertiesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ElementsKindTestJSArrayAddingPropertiesTest>, UniquePtrElementsKindTestJSArrayAddingPropertiesTest>(TestFactoryImpl::<ElementsKindTestJSArrayAddingPropertiesTest>::new_elements_kind_test_js_array_adding_properties_test())).0) as *mut TestFactoryBase)
    };
}

impl ElementsKindTestJSArrayAddingPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_PROPERTIES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestJSArrayAddingPropertiesTestVtable {
        destroy: ElementsKindTestJSArrayAddingPropertiesTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestJSArrayAddingPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestJSArrayAddingPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSArrayAddingElementsTest {
    pub base: TestWithContext,
}

impl ElementsKindTestJSArrayAddingElementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let empty_fixed_array = FactoryBase::<Factory>::empty_fixed_array(factory as *mut FactoryBase<Factory>);
        let empty_property_array =
            FactoryBase::<Factory>::empty_property_array::<Isolate>(factory as *mut FactoryBase<Factory>);
        let value = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_elements_kind(
            factory,
            ElementsKind::PACKED_SMI_ELEMENTS,
            0,
            0,
            ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            AllocationType::Young,
        ));
        let previous_map = DirectHandle::<Map>::with_object(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::PACKED_SMI_ELEMENTS,
            Map::elements_kind(previous_map.arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == previous_map->elements_kind()");
        check!(
            equals_tagged::<PropertyArray, PropertyArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSReceiver::property_array(array.arrow().arrow().arrow() as *const JSReceiver),
                empty_property_array
            ),
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        check!(
            equals_tagged::<FixedArrayBase, FixedArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
                empty_fixed_array
            ),
            c"EQUALS(i_isolate(), array->elements(), empty_fixed_array)"
        );
        check_eq!(
            0,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"0 == Smi::ToInt(array->length())"
        );
        // Adding an indexed element initializes the elements array.
        let mut name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        // No change in elements_kind => no map transition.
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->map() == *previous_map");
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::PACKED_SMI_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == array->map()->elements_kind()");
        check!(
            equals_tagged::<PropertyArray, PropertyArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSReceiver::property_array(array.arrow().arrow().arrow() as *const JSReceiver),
                empty_property_array
            ),
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        check_le_3!(
            1,
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
                JSObject::elements(array.arrow().arrow().arrow() as *const JSObject).arrow()
            )),
            c"1u <= array->elements()->length().value()"
        );
        check_eq!(
            1,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"1 == Smi::ToInt(array->length())"
        );
        // Adding more consecutive elements without a change in the backing store.
        let non_dict_backing_store_limit: u32 = 100;
        for i in 1..non_dict_backing_store_limit {
            name = TestWithIsolate::make_name(this as *mut TestWithIsolate, rt::EMPTY.as_ptr(), i as i32);
            JSObject::define_property_or_element_ignore_attributes(
                DirectHandle::<JSObject>::from_direct_handle_js_array(array),
                DirectHandle::<Name>::from_direct_handle(name),
                value,
                NONE,
            )
            .check();
        }
        // No change in elements_kind => no map transition.
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->map() == *previous_map");
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::PACKED_SMI_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == array->map()->elements_kind()");
        check!(
            equals_tagged::<PropertyArray, PropertyArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSReceiver::property_array(array.arrow().arrow().arrow() as *const JSReceiver),
                empty_property_array
            ),
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        check_le_3!(
            non_dict_backing_store_limit,
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
                JSObject::elements(array.arrow().arrow().arrow() as *const JSObject).arrow()
            )),
            c"non_dict_backing_store_limit <= array->elements()->length().value()"
        );
        check_eq_2!(
            non_dict_backing_store_limit,
            Smi::to_uint(JSArray::length(array.arrow().arrow().arrow()).base),
            c"non_dict_backing_store_limit == Smi::ToUInt(array->length())"
        );
        // Adding an element at an very large index causes a change to
        // DICTIONARY_ELEMENTS.
        let index: i32 = 100000000;
        name = TestWithIsolate::make_name(this as *mut TestWithIsolate, rt::EMPTY.as_ptr(), index);
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value,
            NONE,
        )
        .check();
        // Change in elements_kind => map transition.
        check_ne_3!(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
            c"array->map() != *previous_map"
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::DICTIONARY_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"DICTIONARY_ELEMENTS == array->map()->elements_kind()");
        check!(
            equals_tagged::<PropertyArray, PropertyArray>(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                JSReceiver::property_array(array.arrow().arrow().arrow() as *const JSReceiver),
                empty_property_array
            ),
            c"EQUALS(i_isolate(), array->property_array(), empty_property_array)"
        );
        check_le_3!(
            non_dict_backing_store_limit,
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
                JSObject::elements(array.arrow().arrow().arrow() as *const JSObject).arrow()
            )),
            c"non_dict_backing_store_limit <= array->elements()->length().value()"
        );
        check_le_3!(
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
                JSObject::elements(array.arrow().arrow().arrow() as *const JSObject).arrow()
            )),
            index as u32,
            c"array->elements()->length().value() <= static_cast<uint32_t>(index)"
        );
        check_eq!(
            index + 1,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"index + 1 == Smi::ToInt(array->length())"
        );
    }
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_array_adding_elements_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JSArrayAddingElements".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 255)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 255), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 255), UniquePtrElementsKindTestJSArrayAddingElementsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ElementsKindTestJSArrayAddingElementsTest>, UniquePtrElementsKindTestJSArrayAddingElementsTest>(TestFactoryImpl::<ElementsKindTestJSArrayAddingElementsTest>::new_elements_kind_test_js_array_adding_elements_test())).0) as *mut TestFactoryBase)
    };
}

impl ElementsKindTestJSArrayAddingElementsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestJSArrayAddingElementsTestVtable {
        destroy: ElementsKindTestJSArrayAddingElementsTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestJSArrayAddingElementsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestJSArrayAddingElementsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest {
    pub base: TestWithContext,
}

impl ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let value_smi = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let value_string = DirectHandle::<Object>::from_handle_string(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"value".as_ptr(),
        ));
        let value_double = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            3.1415,
        ));
        let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_elements_kind(
            factory,
            ElementsKind::PACKED_SMI_ELEMENTS,
            0,
            0,
            ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            AllocationType::Young,
        ));
        let mut previous_map = DirectHandle::<Map>::with_object(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::PACKED_SMI_ELEMENTS,
            Map::elements_kind(previous_map.arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == previous_map->elements_kind()");
        check_eq!(
            0,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"0 == Smi::ToInt(array->length())"
        );
        // `array[0] = smi_value` doesn't change the elements_kind.
        let mut name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        // no change in elements_kind => no map transition
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->map() == *previous_map");
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::PACKED_SMI_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"PACKED_SMI_ELEMENTS == array->map()->elements_kind()");
        check_eq!(
            1,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"1 == Smi::ToInt(array->length())"
        );
        // `delete array[0]` does not alter length, but changes the elements_kind.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        check!(
            JSReceiver::delete_property_or_element(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<JSReceiver>::from_direct_handle_js_array(array),
                DirectHandle::<Name>::from_direct_handle(name),
                LanguageMode::Sloppy
            )
            .from_maybe(&false),
            c"JSReceiver::DeletePropertyOrElement(i_isolate(), array, name) .FromMaybe(false)"
        );
        check_ne_3!(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
            c"array->map() != *previous_map"
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_SMI_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_SMI_ELEMENTS == array->map()->elements_kind()");
        check_eq!(
            1,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"1 == Smi::ToInt(array->length())"
        );
        previous_map = direct_handle_tagged::<Tagged<Map>, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // Add a couple of elements again.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"1".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->map() == *previous_map");
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_SMI_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_SMI_ELEMENTS == array->map()->elements_kind()");
        check_eq!(
            2,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"2 == Smi::ToInt(array->length())"
        );
        // Adding a string to the array changes from FAST_HOLEY_SMI to FAST_HOLEY.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_string,
            NONE,
        )
        .check();
        check_ne_3!(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
            c"array->map() != *previous_map"
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == array->map()->elements_kind()");
        check_eq!(
            2,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"2 == Smi::ToInt(array->length())"
        );
        previous_map = direct_handle_tagged::<Tagged<Map>, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // We don't transition back to FAST_SMI even if we remove the string.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->map() == *previous_map");
        // Adding a double doesn't change the map either.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_double,
            NONE,
        )
        .check();
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->map() == *previous_map");
    }
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_SMI_ELEMENTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_array_adding_elements_generalizingi_fast_smi_elements_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_SMI_ELEMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JSArrayAddingElementsGeneralizingiFastSmiElements".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 312)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 312), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 312), UniquePtrElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest>, UniquePtrElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest>(TestFactoryImpl::<ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest>::new_elements_kind_test_js_array_adding_elements_generalizingi_fast_smi_elements_test())).0) as *mut TestFactoryBase)
    };
}

impl ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_SMI_ELEMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTestVtable {
        destroy: ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestJSArrayAddingElementsGeneralizingiFastSmiElementsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest {
    pub base: TestWithContext,
}

impl ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let value_smi = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let value_string = DirectHandle::<Object>::from_handle_string(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"value".as_ptr(),
        ));
        let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_elements_kind(
            factory,
            ElementsKind::PACKED_ELEMENTS,
            0,
            0,
            ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            AllocationType::Young,
        ));
        let mut previous_map = DirectHandle::<Map>::with_object(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::PACKED_ELEMENTS,
            Map::elements_kind(previous_map.arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"PACKED_ELEMENTS == previous_map->elements_kind()");
        check_eq!(
            0,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"0 == Smi::ToInt(array->length())"
        );
        // `array[0] = smi_value` doesn't change the elements_kind.
        let mut name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        // no change in elements_kind => no map transition
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->map() == *previous_map");
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::PACKED_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"PACKED_ELEMENTS == array->map()->elements_kind()");
        check_eq!(
            1,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"1 == Smi::ToInt(array->length())"
        );
        // `delete array[0]` does not alter length, but changes the elements_kind.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        check!(
            JSReceiver::delete_property_or_element(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<JSReceiver>::from_direct_handle_js_array(array),
                DirectHandle::<Name>::from_direct_handle(name),
                LanguageMode::Sloppy
            )
            .from_maybe(&false),
            c"JSReceiver::DeletePropertyOrElement(i_isolate(), array, name) .FromMaybe(false)"
        );
        check_ne_3!(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
            c"array->map() != *previous_map"
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == array->map()->elements_kind()");
        check_eq!(
            1,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"1 == Smi::ToInt(array->length())"
        );
        previous_map = direct_handle_tagged::<Tagged<Map>, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // Add a couple of elements, elements_kind stays HOLEY.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_string,
            NONE,
        )
        .check();
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"1".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->map() == *previous_map");
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == array->map()->elements_kind()");
        check_eq!(
            2,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"2 == Smi::ToInt(array->length())"
        );
    }
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZING_FAST_ELEMENTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_array_adding_elements_generalizing_fast_elements_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZING_FAST_ELEMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JSArrayAddingElementsGeneralizingFastElements".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 384)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 384), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 384), UniquePtrElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest>, UniquePtrElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest>(TestFactoryImpl::<ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest>::new_elements_kind_test_js_array_adding_elements_generalizing_fast_elements_test())).0) as *mut TestFactoryBase)
    };
}

impl ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZING_FAST_ELEMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTestVtable {
        destroy: ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestJSArrayAddingElementsGeneralizingFastElementsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest {
    pub base: TestWithContext,
}

impl ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let value_smi = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let value_string = DirectHandle::<Object>::from_handle_string(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"value".as_ptr(),
        ));
        let value_double = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            3.1415,
        ));
        let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_elements_kind(
            factory,
            ElementsKind::PACKED_SMI_ELEMENTS,
            0,
            0,
            ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            AllocationType::Young,
        ));
        let mut previous_map = DirectHandle::<Map>::with_object(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // `array[0] = value_double` changes |elements_kind| to
        // PACKED_DOUBLE_ELEMENTS.
        let mut name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_double,
            NONE,
        )
        .check();
        check_ne_3!(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
            c"array->map() != *previous_map"
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"PACKED_DOUBLE_ELEMENTS == array->map()->elements_kind()");
        check_eq!(
            1,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"1 == Smi::ToInt(array->length())"
        );
        previous_map = direct_handle_tagged::<Tagged<Map>, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // `array[1] = value_smi` doesn't alter the |elements_kind|.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"1".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_smi,
            NONE,
        )
        .check();
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->map() == *previous_map");
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"PACKED_DOUBLE_ELEMENTS == array->map()->elements_kind()");
        check_eq!(
            2,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"2 == Smi::ToInt(array->length())"
        );
        // `delete array[0]` does not alter length, but changes the elements_kind.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        check!(
            JSReceiver::delete_property_or_element(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<JSReceiver>::from_direct_handle_js_array(array),
                DirectHandle::<Name>::from_direct_handle(name),
                LanguageMode::Sloppy
            )
            .from_maybe(&false),
            c"JSReceiver::DeletePropertyOrElement(i_isolate(), array, name) .FromMaybe(false)"
        );
        check_ne_3!(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
            c"array->map() != *previous_map"
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_DOUBLE_ELEMENTS == array->map()->elements_kind()");
        check_eq!(
            2,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"2 == Smi::ToInt(array->length())"
        );
        previous_map = direct_handle_tagged::<Tagged<Map>, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // Filling the hole `array[0] = value_smi` again doesn't transition back.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_double,
            NONE,
        )
        .check();
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->map() == *previous_map");
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_DOUBLE_ELEMENTS == array->map()->elements_kind()");
        check_eq!(
            2,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"2 == Smi::ToInt(array->length())"
        );
        // Adding a string to the array changes to elements_kind PACKED_ELEMENTS.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"1".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_string,
            NONE,
        )
        .check();
        check_ne_3!(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
            c"array->map() != *previous_map"
        );
        let _cmp = cmp_eq_impl_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            Map::elements_kind(HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"HOLEY_ELEMENTS == array->map()->elements_kind()");
        check_eq!(
            2,
            Smi::to_int(JSArray::length(array.arrow().arrow().arrow()).base),
            c"2 == Smi::ToInt(array->length())"
        );
        previous_map = direct_handle_tagged::<Tagged<Map>, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // Adding a double doesn't change the map.
        name = DirectHandle::<String>::from_handle(TestWithIsolate::make_string(
            this as *mut TestWithIsolate,
            c"0".as_ptr(),
        ));
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_array(array),
            DirectHandle::<Name>::from_direct_handle(name),
            value_double,
            NONE,
        )
        .check();
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject),
            previous_map.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->map() == *previous_map");
    }
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_DOUBLE_ELEMENTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_array_adding_elements_generalizingi_fast_double_elements_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_DOUBLE_ELEMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JSArrayAddingElementsGeneralizingiFastDoubleElements".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 431)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 431), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 431), UniquePtrElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest>, UniquePtrElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest>(TestFactoryImpl::<ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest>::new_elements_kind_test_js_array_adding_elements_generalizingi_fast_double_elements_test())).0) as *mut TestFactoryBase)
    };
}

impl ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ELEMENTS_KIND_TEST_JS_ARRAY_ADDING_ELEMENTS_GENERALIZINGI_FAST_DOUBLE_ELEMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTestVtable {
        destroy: ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestJSArrayAddingElementsGeneralizingiFastDoubleElementsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestIsHoleyElementsKindForReadTest {
    pub base: TestWithContext,
}

impl ElementsKindTestIsHoleyElementsKindForReadTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: i32 = 0;
        while i <= ElementsKind::LAST_ELEMENTS_KIND as i32 {
            let kind = ElementsKind::from_raw(i as u8);
            check_eq_4!(
                elements_kind_is_holey_elements_kind_for_read(kind),
                is_holey_elements_kind_for_read(kind),
                c"ElementsKindIsHoleyElementsKindForRead(kind) == IsHoleyElementsKindForRead(kind)"
            );
            i += 1;
        }
    }
}

pub static ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_FOR_READ_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_is_holey_elements_kind_for_read_test_test_info() {
    *ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_FOR_READ_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IsHoleyElementsKindForRead".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 500)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 500), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 500), UniquePtrElementsKindTestIsHoleyElementsKindForReadTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ElementsKindTestIsHoleyElementsKindForReadTest>, UniquePtrElementsKindTestIsHoleyElementsKindForReadTest>(TestFactoryImpl::<ElementsKindTestIsHoleyElementsKindForReadTest>::new_elements_kind_test_is_holey_elements_kind_for_read_test())).0) as *mut TestFactoryBase)
    };
}

impl ElementsKindTestIsHoleyElementsKindForReadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_FOR_READ_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestIsHoleyElementsKindForReadTestVtable {
        destroy: ElementsKindTestIsHoleyElementsKindForReadTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestIsHoleyElementsKindForReadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestIsHoleyElementsKindForReadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestIsHoleyElementsKindTest {
    pub base: TestWithContext,
}

impl ElementsKindTestIsHoleyElementsKindTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: i32 = 0;
        while i <= ElementsKind::LAST_ELEMENTS_KIND as i32 {
            let kind = ElementsKind::from_raw(i as u8);
            check_eq_4!(
                elements_kind_is_holey_elements_kind(kind),
                is_holey_elements_kind(kind),
                c"ElementsKindIsHoleyElementsKind(kind) == IsHoleyElementsKind(kind)"
            );
            i += 1;
        }
    }
}

pub static ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_is_holey_elements_kind_test_test_info() {
    *ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IsHoleyElementsKind".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 508)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 508), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 508), UniquePtrElementsKindTestIsHoleyElementsKindTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ElementsKindTestIsHoleyElementsKindTest>, UniquePtrElementsKindTestIsHoleyElementsKindTest>(TestFactoryImpl::<ElementsKindTestIsHoleyElementsKindTest>::new_elements_kind_test_is_holey_elements_kind_test())).0) as *mut TestFactoryBase)
    };
}

impl ElementsKindTestIsHoleyElementsKindTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ELEMENTS_KIND_TEST_IS_HOLEY_ELEMENTS_KIND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestIsHoleyElementsKindTestVtable {
        destroy: ElementsKindTestIsHoleyElementsKindTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestIsHoleyElementsKindTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestIsHoleyElementsKindTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestIsFastPackedElementsKindTest {
    pub base: TestWithContext,
}

impl ElementsKindTestIsFastPackedElementsKindTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: i32 = 0;
        while i <= ElementsKind::LAST_ELEMENTS_KIND as i32 {
            let kind = ElementsKind::from_raw(i as u8);
            check_eq_4!(
                elements_kind_is_fast_packed_elements_kind(kind),
                is_fast_packed_elements_kind(kind),
                c"ElementsKindIsFastPackedElementsKind(kind) == IsFastPackedElementsKind(kind)"
            );
            i += 1;
        }
    }
}

pub static ELEMENTS_KIND_TEST_IS_FAST_PACKED_ELEMENTS_KIND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_is_fast_packed_elements_kind_test_test_info() {
    *ELEMENTS_KIND_TEST_IS_FAST_PACKED_ELEMENTS_KIND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IsFastPackedElementsKind".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 515)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 515), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(), 515), UniquePtrElementsKindTestIsFastPackedElementsKindTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ElementsKindTestIsFastPackedElementsKindTest>, UniquePtrElementsKindTestIsFastPackedElementsKindTest>(TestFactoryImpl::<ElementsKindTestIsFastPackedElementsKindTest>::new_elements_kind_test_is_fast_packed_elements_kind_test())).0) as *mut TestFactoryBase)
    };
}

impl ElementsKindTestIsFastPackedElementsKindTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ELEMENTS_KIND_TEST_IS_FAST_PACKED_ELEMENTS_KIND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestIsFastPackedElementsKindTestVtable {
        destroy: ElementsKindTestIsFastPackedElementsKindTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestIsFastPackedElementsKindTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestIsFastPackedElementsKindTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindTestJSArraySetLengthDictionaryElementsTest {
    pub base: TestWithContext,
}

impl ElementsKindTestJSArraySetLengthDictionaryElementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            string_view::of(c"Array"),
        ));
        let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_elements_kind(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            ElementsKind::PACKED_SMI_ELEMENTS,
            0,
            0,
            ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
            AllocationType::Young,
        ));
        // Set array length to 0.
        JSArray::set_length_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate), array, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedSmi, TaggedUnion<Number, TaggedObject>>(
                &raw mut gtest_ar,
                c"Smi::zero()".as_ptr(),
                c"array->length()".as_ptr(),
                &Smi::zero(),
                &JSArray::length(array.arrow().arrow().arrow()),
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
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        532,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(JSObject::has_smi_or_object_elements(
                        array.arrow().arrow().arrow() as *const JSObject
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/elements-kind-unittest.cc"),
                        533,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"array->HasSmiOrObjectElements()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // array[0] = name.
        Object::set_element(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            DirectHandle::<JSAny>::from_direct_handle_js_array(array),
            0,
            DirectHandle::<Object>::from_direct_handle(name),
            ShouldThrow::DontThrow,
        )
        .check();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedSmi, TaggedUnion<Number, TaggedObject>>(
                &raw mut gtest_ar,
                c"Smi::FromInt(1)".as_ptr(),
                c"array->length()".as_ptr(),
                &Smi::from_int(1),
                &JSArray::length(array.arrow().arrow().arrow()),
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
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        538,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut element = DirectHandle::<Object>::from_handle(
            Object::get_element(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<JSAny>::from_direct_handle_js_array(array),
                0,
            )
            .to_handle_checked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, Tagged<String>>(
                &raw mut gtest_ar,
                c"*element".as_ptr(),
                c"*name".as_ptr(),
                &element.deref_object(),
                &name.deref(),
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
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        541,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Set array length with large value exceeding Smi range.
        let large_length = Smi::MAX_VALUE as u32 + 1;
        JSArray::set_length_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate), array, large_length);
        let mut int_length: u32 = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Object::to_array_index(
                        JSArray::length(array.arrow().arrow().arrow()).base,
                        &raw mut int_length
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/elements-kind-unittest.cc"),
                        548,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Object::ToArrayIndex(array->length(), &int_length)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"large_length".as_ptr(),
                c"int_length".as_ptr(),
                &raw const large_length,
                &raw const int_length,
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
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        549,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(JSObject::has_dictionary_elements(
                        array.arrow().arrow().arrow() as *const JSObject
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/elements-kind-unittest.cc"),
                        550,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"array->HasDictionaryElements()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // array[length] = name.
        Object::set_element(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            DirectHandle::<JSAny>::from_direct_handle_js_array(array),
            int_length,
            DirectHandle::<Object>::from_direct_handle(name),
            ShouldThrow::DontThrow,
        )
        .check();
        let mut new_int_length: u32 = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Object::to_array_index(
                        JSArray::length(array.arrow().arrow().arrow()).base,
                        &raw mut new_int_length
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/elements-kind-unittest.cc"),
                        557,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Object::ToArrayIndex(array->length(), &new_int_length)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"int_length + 1".as_ptr(),
                c"new_int_length".as_ptr(),
                &int_length.wrapping_add(1),
                &raw const new_int_length,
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
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        558,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        element = DirectHandle::<Object>::from_handle(
            Object::get_element(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<JSAny>::from_direct_handle_js_array(array),
                int_length,
            )
            .to_handle_checked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, Tagged<String>>(
                &raw mut gtest_ar,
                c"*element".as_ptr(),
                c"*name".as_ptr(),
                &element.deref_object(),
                &name.deref(),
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
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        561,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        element = DirectHandle::<Object>::from_handle(
            Object::get_element(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                DirectHandle::<JSAny>::from_direct_handle_js_array(array),
                0,
            )
            .to_handle_checked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, Tagged<String>>(
                &raw mut gtest_ar,
                c"*element".as_ptr(),
                c"*name".as_ptr(),
                &element.deref_object(),
                &name.deref(),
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
                        c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                        563,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ELEMENTS_KIND_TEST_JS_ARRAY_SET_LENGTH_DICTIONARY_ELEMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_elements_kind_test_js_array_set_length_dictionary_elements_test_test_info() {
    *ELEMENTS_KIND_TEST_JS_ARRAY_SET_LENGTH_DICTIONARY_ELEMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ElementsKindTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"JSArraySetLengthDictionaryElements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                523,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/elements-kind-unittest.cc".as_ptr(),
                523,
            ),
            UniquePtrElementsKindTestJSArraySetLengthDictionaryElementsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ElementsKindTestJSArraySetLengthDictionaryElementsTest>,
                    UniquePtrElementsKindTestJSArraySetLengthDictionaryElementsTest,
                >(TestFactoryImpl::<
                    ElementsKindTestJSArraySetLengthDictionaryElementsTest,
                >::new_elements_kind_test_js_array_set_length_dictionary_elements_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ElementsKindTestJSArraySetLengthDictionaryElementsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ELEMENTS_KIND_TEST_JS_ARRAY_SET_LENGTH_DICTIONARY_ELEMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ElementsKindTestJSArraySetLengthDictionaryElementsTestVtable {
        destroy: ElementsKindTestJSArraySetLengthDictionaryElementsTest::destroy,
        delete: |p0| unsafe {
            ElementsKindTestJSArraySetLengthDictionaryElementsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ElementsKindTestJSArraySetLengthDictionaryElementsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
