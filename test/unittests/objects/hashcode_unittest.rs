// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/hashcode-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrHashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest,
    UniquePtrHashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest,
    UniquePtrHashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest,
    UniquePtrHashcodeTestAddHashCodeToSlowObjectTest, UniquePtrHashcodeTestHalfSipHashQualityTest,
    UniquePtrHashcodeTestSeededHashQualityTest,
    UniquePtrHashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest,
    UniquePtrHashcodeTestTransitionFastWithPropertyArrayTest,
    UniquePtrHashcodeTestTransitionFastWithPropertyArrayToSlowTest,
    UniquePtrHashcodeTestTransitionSlowToFastWithPropertyArrayTest,
    UniquePtrHashcodeTestTransitionSlowToFastWithoutPropertiesTest, UniquePtrHashcodeTestTransitionSlowToSlowTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{check, check_eq, check_gt, check_lt, v8_fatal};
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::cast;
use crate::src::objects::dictionary::{BaseNameDictionary, NameDictionary, NameDictionaryShape};
use crate::src::objects::heap_object::{is_name_dictionary, is_property_array};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, PropertyNormalizationMode};
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::compute_seeded_hash;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_object;
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_object_undefined, cmp_eq_impl_smi_fixed_array, cmp_eq_impl_smi_smi,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_hashcode_test;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::siphash::halfsiphash::halfsiphash;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest {
    pub base: TestWithContext,
}

rt::derives!(HashcodeTest, base: TestWithContext);

impl HashcodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HASHCODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    #[inline]
    pub unsafe fn get_global(&self, name: Ptr<i8>) -> DirectHandle<JSObject> {
        let str_name = <DirectHandle<String>>::from_handle(
            TestWithIsolate::i_isolate(self).factory().internalize_utf8_string(string_view::from_value(name)),
        );
        let value = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle_js_global_object(TestWithIsolate::i_isolate(self).global_object()),
                DirectHandle::from_direct_handle(str_name),
            )
            .to_handle_checked_2(),
        );
        cast::<JSObject, Object, _, _>(value)
    }

    #[inline]
    pub unsafe fn add_to_set_and_get_hash(&self, obj: DirectHandle<JSObject>, has_fast_properties: bool) -> i32 {
        check_eq!(has_fast_properties, obj.has_fast_properties(), c"has_fast_properties == obj->HasFastProperties()");
        let _cmp = cmp_eq_impl_object_undefined(
            ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).undefined_value(),
            Object::get_hash(TaggedObject::from_tagged_impl(obj.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(i_isolate()).undefined_value() == Object::GetHash(*obj)");
        let set = TestWithIsolate::i_isolate(self).factory().new_ordered_hash_set();
        OrderedHashSet::add_handle(
            TestWithIsolate::i_isolate(self),
            set,
            DirectHandle::from_direct_handle_js_object(obj),
        );
        check_eq!(has_fast_properties, obj.has_fast_properties(), c"has_fast_properties == obj->HasFastProperties()");
        Smi::to_int(Object::get_hash(TaggedObject::from_tagged_impl(obj.deref().base.base)))
    }

    #[inline]
    pub unsafe fn get_property_dictionary_hash(&self, obj: DirectHandle<JSObject>) -> i32 {
        obj.property_dictionary()
            .hash::<{ BaseNameDictionary::<NameDictionary, NameDictionaryShape>::OBJECT_HASH_INDEX }>()
    }

    #[inline]
    pub unsafe fn get_property_dictionary_length(&self, obj: DirectHandle<JSObject>) -> u32 {
        *Ptr::to(&mut obj.property_dictionary().length()).value_move()
    }

    #[inline]
    pub unsafe fn check_is_dictionary_mode_object(&self, obj: DirectHandle<JSObject>) {
        check!(
            is_name_dictionary(obj.raw_properties_or_hash().base),
            c"IsNameDictionary(obj->raw_properties_or_hash())"
        );
    }

    #[inline]
    pub unsafe fn check_fast_object(&self, obj: DirectHandle<JSObject>, hash: i32) {
        check!(obj.has_fast_properties(), c"obj->HasFastProperties()");
        check!(is_property_array(obj.raw_properties_or_hash().base), c"IsPropertyArray(obj->raw_properties_or_hash())");
        let _cmp = cmp_eq_impl_smi_object(
            Smi::from_int(hash),
            Object::get_hash(TaggedObject::from_tagged_impl(obj.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(hash) == Object::GetHash(*obj)");
        check_eq!(hash, obj.property_array().hash(), c"hash == obj->property_array()->Hash()");
    }

    #[inline]
    pub unsafe fn check_dictionary_object(&self, obj: DirectHandle<JSObject>, hash: i32) {
        check!(!obj.has_fast_properties(), c"!obj->HasFastProperties()");
        self.check_is_dictionary_mode_object(obj);
        let _cmp = cmp_eq_impl_smi_object(
            Smi::from_int(hash),
            Object::get_hash(TaggedObject::from_tagged_impl(obj.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(hash) == Object::GetHash(*obj)");
        check_eq!(hash, self.get_property_dictionary_hash(obj), c"hash == GetPropertyDictionaryHash(obj)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTest),
    pub delete: unsafe fn(*mut HashcodeTest),
    pub set_up: unsafe fn(*mut HashcodeTest),
    pub tear_down: unsafe fn(*mut HashcodeTest),
    pub test_body: unsafe fn(*mut HashcodeTest),
    pub setup: unsafe fn(*mut HashcodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_VTABLE: rt::Const<(rt::VTable<HashcodeTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestVtable {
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
pub struct HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest {
    pub base: HashcodeTest,
}

rt::derives!(HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest, base: HashcodeTest);

impl HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest {
    pub unsafe fn test_body(&self) {
        let obj = <DirectHandle<JSObject>>::from_handle(TestWithIsolate::i_isolate(self).factory().new_js_object(
            DirectHandle::from_handle(TestWithIsolate::i_isolate(self).object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        check!(obj.has_fast_properties(), c"obj->HasFastProperties()");
        let hash = self.add_to_set_and_get_hash(obj, true);
        let _cmp = cmp_eq_impl_smi_smi(Smi::from_int(hash), obj.raw_properties_or_hash());
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(hash) == obj->raw_properties_or_hash()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashcodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddHashCodeToFastObjectWithoutProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/hashcode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 86)).0), get_type_id_hashcode_test(), SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 86), SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 86), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest>(TestFactoryImpl::<HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest>::new_hashcode_test_add_hash_code_to_fast_object_without_properties_test())).0).release().cast())
    };
}

impl HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HashcodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITHOUT_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashcodeTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest),
    pub delete: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest),
    pub set_up: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest),
    pub tear_down: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest),
    pub test_body: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest),
    pub setup:
        unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITHOUT_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTestVtable {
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
pub struct HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest {
    pub base: HashcodeTest,
}

rt::derives!(HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest, base: HashcodeTest);

impl HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest {
    pub unsafe fn test_body(&self) {
        let source = c" var x = { a: 1};".p();
        TestWithIsolate::run_js(self, source);
        let obj = self.get_global(c"x".p());
        let _cmp = cmp_eq_impl_smi_fixed_array(
            ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).empty_fixed_array(),
            obj.raw_properties_or_hash(),
        );
        rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(i_isolate()).empty_fixed_array() == obj->raw_properties_or_hash()");
        let hash = self.add_to_set_and_get_hash(obj, true);
        let _cmp = cmp_eq_impl_smi_smi(Smi::from_int(hash), obj.raw_properties_or_hash());
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(hash) == obj->raw_properties_or_hash()");
    }
}

pub static HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_IN_OBJECT_PROPERTIES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_hashcode_test_add_hash_code_to_fast_object_with_in_object_properties_test_test_info() {
    *HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_IN_OBJECT_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashcodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddHashCodeToFastObjectWithInObjectProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/hashcode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 95)).0), get_type_id_hashcode_test(), SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 95), SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 95), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest>(TestFactoryImpl::<HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest>::new_hashcode_test_add_hash_code_to_fast_object_with_in_object_properties_test())).0).release().cast())
    };
}

impl HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HashcodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_IN_OBJECT_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashcodeTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest),
    pub delete: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest),
    pub set_up: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest),
    pub tear_down: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest),
    pub test_body: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest),
    pub setup: unsafe fn(
        *mut HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_IN_OBJECT_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTestVtable {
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
pub struct HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest {
    pub base: HashcodeTest,
}

rt::derives!(HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest, base: HashcodeTest);

impl HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest {
    pub unsafe fn test_body(&self) {
        let source = c" var x = {};  x.a = 1; x.b = 2; x.c = 3; x.d = 4; x.e = 5; ".p();
        TestWithIsolate::run_js(self, source);
        let obj = self.get_global(c"x".p());
        check!(obj.has_fast_properties(), c"obj->HasFastProperties()");
        let hash = self.add_to_set_and_get_hash(obj, true);
        self.check_fast_object(obj, hash);
    }
}

pub static HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_PROPERTIES_ARRAY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hashcode_test_add_hash_code_to_fast_object_with_properties_array_test_test_info() {
    *HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_PROPERTIES_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashcodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddHashCodeToFastObjectWithPropertiesArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/hashcode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 107)).0), get_type_id_hashcode_test(), SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 107), SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 107), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest>(TestFactoryImpl::<HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest>::new_hashcode_test_add_hash_code_to_fast_object_with_properties_array_test())).0).release().cast())
    };
}

impl HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HashcodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_PROPERTIES_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashcodeTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest),
    pub delete: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest),
    pub set_up: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest),
    pub tear_down: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest),
    pub test_body: unsafe fn(*mut HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest),
    pub setup: unsafe fn(
        *mut HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_PROPERTIES_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTestVtable {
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
pub struct HashcodeTestAddHashCodeToSlowObjectTest {
    pub base: HashcodeTest,
}

rt::derives!(HashcodeTestAddHashCodeToSlowObjectTest, base: HashcodeTest);

impl HashcodeTestAddHashCodeToSlowObjectTest {
    pub unsafe fn test_body(&self) {
        let obj = <DirectHandle<JSObject>>::from_handle(TestWithIsolate::i_isolate(self).factory().new_js_object(
            DirectHandle::from_handle(TestWithIsolate::i_isolate(self).object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        check!(obj.has_fast_properties(), c"obj->HasFastProperties()");
        JSObject::normalize_properties(
            TestWithIsolate::i_isolate(self),
            obj,
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
            0,
            c"cctest/test-hashcode".p(),
        );
        self.check_is_dictionary_mode_object(obj);
        let hash = self.add_to_set_and_get_hash(obj, false);
        self.check_dictionary_object(obj, hash);
    }
}

pub static HASHCODE_TEST_ADD_HASH_CODE_TO_SLOW_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hashcode_test_add_hash_code_to_slow_object_test_test_info() {
    *HASHCODE_TEST_ADD_HASH_CODE_TO_SLOW_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashcodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddHashCodeToSlowObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/hashcode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 120)).0), get_type_id_hashcode_test(), SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 120), SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 120), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashcodeTestAddHashCodeToSlowObjectTest>(TestFactoryImpl::<HashcodeTestAddHashCodeToSlowObjectTest>::new_hashcode_test_add_hash_code_to_slow_object_test())).0).release().cast())
    };
}

impl HashcodeTestAddHashCodeToSlowObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HashcodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HASHCODE_TEST_ADD_HASH_CODE_TO_SLOW_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashcodeTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestAddHashCodeToSlowObjectTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTestAddHashCodeToSlowObjectTest),
    pub delete: unsafe fn(*mut HashcodeTestAddHashCodeToSlowObjectTest),
    pub set_up: unsafe fn(*mut HashcodeTestAddHashCodeToSlowObjectTest),
    pub tear_down: unsafe fn(*mut HashcodeTestAddHashCodeToSlowObjectTest),
    pub test_body: unsafe fn(*mut HashcodeTestAddHashCodeToSlowObjectTest),
    pub setup: unsafe fn(*mut HashcodeTestAddHashCodeToSlowObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_ADD_HASH_CODE_TO_SLOW_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<HashcodeTestAddHashCodeToSlowObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestAddHashCodeToSlowObjectTestVtable {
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
pub struct HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest {
    pub base: HashcodeTest,
}

rt::derives!(HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest, base: HashcodeTest);

impl HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest {
    pub unsafe fn test_body(&self) {
        let source = c" var x = { }; x.a = 1; x.b = 2; x.c = 3; x.d = 4;".p();
        TestWithIsolate::run_js(self, source);
        let obj = self.get_global(c"x".p());
        check!(obj.has_fast_properties(), c"obj->HasFastProperties()");
        let hash = self.add_to_set_and_get_hash(obj, true);
        let _cmp = cmp_eq_impl_smi_smi(Smi::from_int(hash), obj.raw_properties_or_hash());
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(hash) == obj->raw_properties_or_hash()");
        let length = *Ptr::to(&mut obj.property_array().length()).value_move();
        TestWithIsolate::run_js(self, c"x.e = 5;".p());
        check_gt!(
            *Ptr::to(&mut obj.property_array().length()).value_move(),
            length,
            c"obj->property_array()->length().value() > length"
        );
        self.check_fast_object(obj, hash);
    }
}

pub static HASHCODE_TEST_TRANSITION_FAST_WITH_IN_OBJECT_TO_FAST_WITH_PROPERTY_ARRAY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_hashcode_test_transition_fast_with_in_object_to_fast_with_property_array_test_test_info() {
    *HASHCODE_TEST_TRANSITION_FAST_WITH_IN_OBJECT_TO_FAST_WITH_PROPERTY_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashcodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionFastWithInObjectToFastWithPropertyArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/hashcode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 133)).0), get_type_id_hashcode_test(), SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 133), SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 133), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest>(TestFactoryImpl::<HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest>::new_hashcode_test_transition_fast_with_in_object_to_fast_with_property_array_test())).0).release().cast())
    };
}

impl HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HashcodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HASHCODE_TEST_TRANSITION_FAST_WITH_IN_OBJECT_TO_FAST_WITH_PROPERTY_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashcodeTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest),
    pub delete: unsafe fn(*mut HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest),
    pub set_up: unsafe fn(*mut HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest),
    pub tear_down: unsafe fn(*mut HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest),
    pub test_body: unsafe fn(*mut HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest),
    pub setup: unsafe fn(
        *mut HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_TRANSITION_FAST_WITH_IN_OBJECT_TO_FAST_WITH_PROPERTY_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTestVtable {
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
pub struct HashcodeTestTransitionFastWithPropertyArrayTest {
    pub base: HashcodeTest,
}

rt::derives!(HashcodeTestTransitionFastWithPropertyArrayTest, base: HashcodeTest);

impl HashcodeTestTransitionFastWithPropertyArrayTest {
    pub unsafe fn test_body(&self) {
        let source = c" var x = { }; x.a = 1; x.b = 2; x.c = 3; x.d = 4; x.e = 5; ".p();
        TestWithIsolate::run_js(self, source);
        let obj = self.get_global(c"x".p());
        check!(is_property_array(obj.raw_properties_or_hash().base), c"IsPropertyArray(obj->raw_properties_or_hash())");
        let hash = self.add_to_set_and_get_hash(obj, true);
        check_eq!(hash, obj.property_array().hash(), c"hash == obj->property_array()->Hash()");
        let length = *Ptr::to(&mut obj.property_array().length()).value_move();
        TestWithIsolate::run_js(self, c"x.f = 2; x.g = 5; x.h = 2".p());
        check_gt!(
            *Ptr::to(&mut obj.property_array().length()).value_move(),
            length,
            c"obj->property_array()->length().value() > length"
        );
        self.check_fast_object(obj, hash);
    }
}

pub static HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hashcode_test_transition_fast_with_property_array_test_test_info() {
    *HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashcodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionFastWithPropertyArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/hashcode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 151)).0), get_type_id_hashcode_test(), SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 151), SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashcodeTestTransitionFastWithPropertyArrayTest>(TestFactoryImpl::<HashcodeTestTransitionFastWithPropertyArrayTest>::new_hashcode_test_transition_fast_with_property_array_test())).0).release().cast())
    };
}

impl HashcodeTestTransitionFastWithPropertyArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HashcodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashcodeTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestTransitionFastWithPropertyArrayTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTestTransitionFastWithPropertyArrayTest),
    pub delete: unsafe fn(*mut HashcodeTestTransitionFastWithPropertyArrayTest),
    pub set_up: unsafe fn(*mut HashcodeTestTransitionFastWithPropertyArrayTest),
    pub tear_down: unsafe fn(*mut HashcodeTestTransitionFastWithPropertyArrayTest),
    pub test_body: unsafe fn(*mut HashcodeTestTransitionFastWithPropertyArrayTest),
    pub setup: unsafe fn(*mut HashcodeTestTransitionFastWithPropertyArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<HashcodeTestTransitionFastWithPropertyArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestTransitionFastWithPropertyArrayTestVtable {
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
pub struct HashcodeTestTransitionFastWithPropertyArrayToSlowTest {
    pub base: HashcodeTest,
}

rt::derives!(HashcodeTestTransitionFastWithPropertyArrayToSlowTest, base: HashcodeTest);

impl HashcodeTestTransitionFastWithPropertyArrayToSlowTest {
    pub unsafe fn test_body(&self) {
        let source = c" var x = { }; x.a = 1; x.b = 2; x.c = 3; x.d = 4; x.e = 5; ".p();
        TestWithIsolate::run_js(self, source);
        let obj = self.get_global(c"x".p());
        check!(is_property_array(obj.raw_properties_or_hash().base), c"IsPropertyArray(obj->raw_properties_or_hash())");
        let hash = self.add_to_set_and_get_hash(obj, true);
        check!(is_property_array(obj.raw_properties_or_hash().base), c"IsPropertyArray(obj->raw_properties_or_hash())");
        check_eq!(hash, obj.property_array().hash(), c"hash == obj->property_array()->Hash()");
        JSObject::normalize_properties(
            TestWithIsolate::i_isolate(self),
            obj,
            PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES,
            0,
            c"cctest/test-hashcode".p(),
        );
        self.check_dictionary_object(obj, hash);
    }
}

pub static HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TO_SLOW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hashcode_test_transition_fast_with_property_array_to_slow_test_test_info() {
    *HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TO_SLOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashcodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionFastWithPropertyArrayToSlow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/hashcode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 169)).0), get_type_id_hashcode_test(), SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 169), SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 169), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashcodeTestTransitionFastWithPropertyArrayToSlowTest>(TestFactoryImpl::<HashcodeTestTransitionFastWithPropertyArrayToSlowTest>::new_hashcode_test_transition_fast_with_property_array_to_slow_test())).0).release().cast())
    };
}

impl HashcodeTestTransitionFastWithPropertyArrayToSlowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HashcodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TO_SLOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashcodeTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestTransitionFastWithPropertyArrayToSlowTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTestTransitionFastWithPropertyArrayToSlowTest),
    pub delete: unsafe fn(*mut HashcodeTestTransitionFastWithPropertyArrayToSlowTest),
    pub set_up: unsafe fn(*mut HashcodeTestTransitionFastWithPropertyArrayToSlowTest),
    pub tear_down: unsafe fn(*mut HashcodeTestTransitionFastWithPropertyArrayToSlowTest),
    pub test_body: unsafe fn(*mut HashcodeTestTransitionFastWithPropertyArrayToSlowTest),
    pub setup:
        unsafe fn(*mut HashcodeTestTransitionFastWithPropertyArrayToSlowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TO_SLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<HashcodeTestTransitionFastWithPropertyArrayToSlowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestTransitionFastWithPropertyArrayToSlowTestVtable {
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
pub struct HashcodeTestTransitionSlowToSlowTest {
    pub base: HashcodeTest,
}

rt::derives!(HashcodeTestTransitionSlowToSlowTest, base: HashcodeTest);

impl HashcodeTestTransitionSlowToSlowTest {
    pub unsafe fn test_body(&self) {
        let source = c" var x = {}; ".p();
        TestWithIsolate::run_js(self, source);
        let obj = self.get_global(c"x".p());
        JSObject::normalize_properties(
            TestWithIsolate::i_isolate(self),
            obj,
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
            0,
            c"cctest/test-hashcode".p(),
        );
        self.check_is_dictionary_mode_object(obj);
        let hash = self.add_to_set_and_get_hash(obj, false);
        check_eq!(hash, self.get_property_dictionary_hash(obj), c"hash == GetPropertyDictionaryHash(obj)");
        let length = self.get_property_dictionary_length(obj);
        TestWithIsolate::run_js(self, c"for(var i = 0; i < 10; i++) { x['f'+i] = i };".p());
        check!(self.get_property_dictionary_length(obj) > length, c"GetPropertyDictionaryLength(obj) > length");
        self.check_dictionary_object(obj, hash);
    }
}

pub static HASHCODE_TEST_TRANSITION_SLOW_TO_SLOW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hashcode_test_transition_slow_to_slow_test_test_info() {
    *HASHCODE_TEST_TRANSITION_SLOW_TO_SLOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashcodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionSlowToSlow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/hashcode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 187)).0), get_type_id_hashcode_test(), SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 187), SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 187), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashcodeTestTransitionSlowToSlowTest>(TestFactoryImpl::<HashcodeTestTransitionSlowToSlowTest>::new_hashcode_test_transition_slow_to_slow_test())).0).release().cast())
    };
}

impl HashcodeTestTransitionSlowToSlowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HashcodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HASHCODE_TEST_TRANSITION_SLOW_TO_SLOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashcodeTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestTransitionSlowToSlowTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTestTransitionSlowToSlowTest),
    pub delete: unsafe fn(*mut HashcodeTestTransitionSlowToSlowTest),
    pub set_up: unsafe fn(*mut HashcodeTestTransitionSlowToSlowTest),
    pub tear_down: unsafe fn(*mut HashcodeTestTransitionSlowToSlowTest),
    pub test_body: unsafe fn(*mut HashcodeTestTransitionSlowToSlowTest),
    pub setup: unsafe fn(*mut HashcodeTestTransitionSlowToSlowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_TRANSITION_SLOW_TO_SLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<HashcodeTestTransitionSlowToSlowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestTransitionSlowToSlowTestVtable {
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
pub struct HashcodeTestTransitionSlowToFastWithoutPropertiesTest {
    pub base: HashcodeTest,
}

rt::derives!(HashcodeTestTransitionSlowToFastWithoutPropertiesTest, base: HashcodeTest);

impl HashcodeTestTransitionSlowToFastWithoutPropertiesTest {
    pub unsafe fn test_body(&self) {
        let obj = <DirectHandle<JSObject>>::from_handle(TestWithIsolate::i_isolate(self).factory().new_js_object(
            DirectHandle::from_handle(TestWithIsolate::i_isolate(self).object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::normalize_properties(
            TestWithIsolate::i_isolate(self),
            obj,
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
            0,
            c"cctest/test-hashcode".p(),
        );
        self.check_is_dictionary_mode_object(obj);
        let hash = self.add_to_set_and_get_hash(obj, false);
        check_eq!(hash, self.get_property_dictionary_hash(obj), c"hash == GetPropertyDictionaryHash(obj)");
        JSObject::migrate_slow_to_fast(obj, 0, c"cctest/test-hashcode".p());
        let _cmp = cmp_eq_impl_smi_object(
            Smi::from_int(hash),
            Object::get_hash(TaggedObject::from_tagged_impl(obj.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(hash) == Object::GetHash(*obj)");
    }
}

pub static HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITHOUT_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hashcode_test_transition_slow_to_fast_without_properties_test_test_info() {
    *HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITHOUT_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashcodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionSlowToFastWithoutProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/hashcode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_hashcode_test(), SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 205), SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashcodeTestTransitionSlowToFastWithoutPropertiesTest>(TestFactoryImpl::<HashcodeTestTransitionSlowToFastWithoutPropertiesTest>::new_hashcode_test_transition_slow_to_fast_without_properties_test())).0).release().cast())
    };
}

impl HashcodeTestTransitionSlowToFastWithoutPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HashcodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITHOUT_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashcodeTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestTransitionSlowToFastWithoutPropertiesTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTestTransitionSlowToFastWithoutPropertiesTest),
    pub delete: unsafe fn(*mut HashcodeTestTransitionSlowToFastWithoutPropertiesTest),
    pub set_up: unsafe fn(*mut HashcodeTestTransitionSlowToFastWithoutPropertiesTest),
    pub tear_down: unsafe fn(*mut HashcodeTestTransitionSlowToFastWithoutPropertiesTest),
    pub test_body: unsafe fn(*mut HashcodeTestTransitionSlowToFastWithoutPropertiesTest),
    pub setup:
        unsafe fn(*mut HashcodeTestTransitionSlowToFastWithoutPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITHOUT_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<HashcodeTestTransitionSlowToFastWithoutPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestTransitionSlowToFastWithoutPropertiesTestVtable {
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
pub struct HashcodeTestTransitionSlowToFastWithPropertyArrayTest {
    pub base: HashcodeTest,
}

rt::derives!(HashcodeTestTransitionSlowToFastWithPropertyArrayTest, base: HashcodeTest);

impl HashcodeTestTransitionSlowToFastWithPropertyArrayTest {
    pub unsafe fn test_body(&self) {
        let source = c" var x = Object.create(null);  for(var i = 0; i < 10; i++) { x['f'+i] = i }; ".p();
        TestWithIsolate::run_js(self, source);
        let obj = self.get_global(c"x".p());
        self.check_is_dictionary_mode_object(obj);
        let hash = self.add_to_set_and_get_hash(obj, false);
        check_eq!(hash, self.get_property_dictionary_hash(obj), c"hash == GetPropertyDictionaryHash(obj)");
        JSObject::migrate_slow_to_fast(obj, 0, c"cctest/test-hashcode".p());
        self.check_fast_object(obj, hash);
    }
}

pub static HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITH_PROPERTY_ARRAY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hashcode_test_transition_slow_to_fast_with_property_array_test_test_info() {
    *HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITH_PROPERTY_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashcodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionSlowToFastWithPropertyArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/hashcode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 219)).0), get_type_id_hashcode_test(), SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 219), SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/hashcode-unittest.cc".p(), 219), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashcodeTestTransitionSlowToFastWithPropertyArrayTest>(TestFactoryImpl::<HashcodeTestTransitionSlowToFastWithPropertyArrayTest>::new_hashcode_test_transition_slow_to_fast_with_property_array_test())).0).release().cast())
    };
}

impl HashcodeTestTransitionSlowToFastWithPropertyArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HashcodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITH_PROPERTY_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashcodeTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestTransitionSlowToFastWithPropertyArrayTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTestTransitionSlowToFastWithPropertyArrayTest),
    pub delete: unsafe fn(*mut HashcodeTestTransitionSlowToFastWithPropertyArrayTest),
    pub set_up: unsafe fn(*mut HashcodeTestTransitionSlowToFastWithPropertyArrayTest),
    pub tear_down: unsafe fn(*mut HashcodeTestTransitionSlowToFastWithPropertyArrayTest),
    pub test_body: unsafe fn(*mut HashcodeTestTransitionSlowToFastWithPropertyArrayTest),
    pub setup:
        unsafe fn(*mut HashcodeTestTransitionSlowToFastWithPropertyArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITH_PROPERTY_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<HashcodeTestTransitionSlowToFastWithPropertyArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestTransitionSlowToFastWithPropertyArrayTestVtable {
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

pub unsafe fn test_integer_hash_quality_i32(
    samples_log2: i32,
    num_buckets_log2: i32,
    seed: usize,
    max_var: f64,
    hash_function: Option<unsafe fn(u32, usize) -> u32>,
) {
    let samples: i32 = 1i32.wrapping_shl(samples_log2 as u32);
    let num_buckets: i32 = 1i32.wrapping_shl(num_buckets_log2 as u32);
    let mean: i32 = rt::div(samples, num_buckets);
    let buckets = rt::operator_new_array(rt::array_size::<i32>(num_buckets as usize, 0)).cast::<i32>();
    for i in 0..num_buckets {
        *buckets.offset(i as isize).m() = 0;
    }
    for i in 0..samples {
        let hash: u32 = rt::known(hash_function)(i as u32, seed);
        let p = buckets.offset(rt::rem(hash, num_buckets as u32) as isize);
        *p.m() = (*p).wrapping_add(1);
    }
    let mut sum_deviation: i32 = 0;
    for i in 0..num_buckets {
        let deviation = (*buckets.offset(i as isize)).wrapping_sub(mean).wrapping_abs();
        sum_deviation = sum_deviation.wrapping_add(deviation.wrapping_mul(deviation));
    }
    if !buckets.is_null() {
        rt::operator_delete_array(buckets.cast::<rt::c_void>());
    }
    let variation_coefficient: f64 = rt::math::sqrt(sum_deviation as f64 * 1.0 / num_buckets as f64) / mean as f64;
    rt::printf(
        c"samples: 1 << %2d, buckets: 1 << %2d, var_coeff: %0.3f\n".p(),
        rt::va!(samples_log2, num_buckets_log2, variation_coefficient),
    );
    check_lt!(variation_coefficient, max_var, c"variation_coefficient < max_var");
}

pub unsafe fn half_sip_hash(key: u32, seed: usize) -> u32 { halfsiphash(key, seed) }

pub unsafe fn seeded_hash(key: u32, seed: usize) -> u32 { compute_seeded_hash(key, seed) }

pub unsafe fn test_integer_hash_quality(hash_function: Option<unsafe fn(u32, usize) -> u32>) {
    test_integer_hash_quality_i32(17, 13, 0x123456789ABCDEF, 0.4, hash_function);
    test_integer_hash_quality_i32(16, 12, 0x123456789ABCDEF, 0.4, hash_function);
    test_integer_hash_quality_i32(15, 11, 0xFEDCBA987654321, 0.4, hash_function);
    test_integer_hash_quality_i32(14, 10, 0xFEDCBA987654321, 0.4, hash_function);
    test_integer_hash_quality_i32(13, 9, 1, 0.4, hash_function);
    test_integer_hash_quality_i32(12, 8, 1, 0.4, hash_function);
    test_integer_hash_quality_i32(17, 10, 0x123456789ABCDEF, 0.2, hash_function);
    test_integer_hash_quality_i32(16, 9, 0x123456789ABCDEF, 0.2, hash_function);
    test_integer_hash_quality_i32(15, 8, 0xFEDCBA987654321, 0.2, hash_function);
    test_integer_hash_quality_i32(14, 7, 0xFEDCBA987654321, 0.2, hash_function);
    test_integer_hash_quality_i32(13, 6, 1, 0.2, hash_function);
    test_integer_hash_quality_i32(12, 5, 1, 0.2, hash_function);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestHalfSipHashQualityTest {
    pub base: HashcodeTest,
}

rt::derives!(HashcodeTestHalfSipHashQualityTest, base: HashcodeTest);

impl HashcodeTestHalfSipHashQualityTest {
    pub unsafe fn test_body(&self) { test_integer_hash_quality(Some(half_sip_hash)); }
}

pub static HASHCODE_TEST_HALF_SIP_HASH_QUALITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hashcode_test_half_sip_hash_quality_test_test_info() {
    *HASHCODE_TEST_HALF_SIP_HASH_QUALITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HashcodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"HalfSipHashQuality".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/hashcode-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    292,
                ))
                .0,
            ),
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".p(),
                292,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".p(),
                292,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHashcodeTestHalfSipHashQualityTest>(
                    TestFactoryImpl::<HashcodeTestHalfSipHashQualityTest>::new_hashcode_test_half_sip_hash_quality_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HashcodeTestHalfSipHashQualityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HashcodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HASHCODE_TEST_HALF_SIP_HASH_QUALITY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashcodeTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestHalfSipHashQualityTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTestHalfSipHashQualityTest),
    pub delete: unsafe fn(*mut HashcodeTestHalfSipHashQualityTest),
    pub set_up: unsafe fn(*mut HashcodeTestHalfSipHashQualityTest),
    pub tear_down: unsafe fn(*mut HashcodeTestHalfSipHashQualityTest),
    pub test_body: unsafe fn(*mut HashcodeTestHalfSipHashQualityTest),
    pub setup: unsafe fn(*mut HashcodeTestHalfSipHashQualityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_HALF_SIP_HASH_QUALITY_TEST_VTABLE: rt::Const<(
    rt::VTable<HashcodeTestHalfSipHashQualityTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestHalfSipHashQualityTestVtable {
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
pub struct HashcodeTestSeededHashQualityTest {
    pub base: HashcodeTest,
}

rt::derives!(HashcodeTestSeededHashQualityTest, base: HashcodeTest);

impl HashcodeTestSeededHashQualityTest {
    pub unsafe fn test_body(&self) { test_integer_hash_quality(Some(seeded_hash)); }
}

pub static HASHCODE_TEST_SEEDED_HASH_QUALITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hashcode_test_seeded_hash_quality_test_test_info() {
    *HASHCODE_TEST_SEEDED_HASH_QUALITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HashcodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SeededHashQuality".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/hashcode-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    296,
                ))
                .0,
            ),
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".p(),
                296,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".p(),
                296,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHashcodeTestSeededHashQualityTest>(
                    TestFactoryImpl::<HashcodeTestSeededHashQualityTest>::new_hashcode_test_seeded_hash_quality_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HashcodeTestSeededHashQualityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HashcodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HASHCODE_TEST_SEEDED_HASH_QUALITY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashcodeTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestSeededHashQualityTestVtable {
    pub destroy: unsafe fn(*mut HashcodeTestSeededHashQualityTest),
    pub delete: unsafe fn(*mut HashcodeTestSeededHashQualityTest),
    pub set_up: unsafe fn(*mut HashcodeTestSeededHashQualityTest),
    pub tear_down: unsafe fn(*mut HashcodeTestSeededHashQualityTest),
    pub test_body: unsafe fn(*mut HashcodeTestSeededHashQualityTest),
    pub setup: unsafe fn(*mut HashcodeTestSeededHashQualityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHCODE_TEST_SEEDED_HASH_QUALITY_TEST_VTABLE: rt::Const<(
    rt::VTable<HashcodeTestSeededHashQualityTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashcodeTestSeededHashQualityTestVtable {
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
