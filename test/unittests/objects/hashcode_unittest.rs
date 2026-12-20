// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/hashcode-unittest.cc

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
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{check, check_eq, check_eq_4, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::copies::base::logging::cmp_gt_impl_lhs_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::cast;
use crate::src::objects::dictionary::{BaseNameDictionary, NameDictionary, NameDictionaryShape};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{is_name_dictionary, is_property_array};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, PropertyNormalizationMode};
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::compute_seeded_hash;
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_smi_object, cmp_lt_impl};
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_object_undefined, cmp_eq_impl_smi_fixed_array, cmp_eq_impl_smi_smi,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_hashcode_test;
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
use crate::third_party::siphash::halfsiphash::halfsiphash;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl HashcodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const HASHCODE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub unsafe fn get_global(this: *mut Self, name: *const i8) -> DirectHandle<JSObject> {
        let str_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
        ));
        let value = DirectHandle::<Object>::from_handle(Object::get_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_global_object(Isolate::global_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))), DirectHandle::<Name>::from_direct_handle(str_name)).to_handle_checked());
        cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(value)
    }

    #[inline]
    pub unsafe fn add_to_set_and_get_hash(
        this: *mut Self,
        obj: DirectHandle<JSObject>,
        has_fast_properties: bool,
    ) -> i32 {
        check_eq_4!(
            has_fast_properties,
            JSReceiver::has_fast_properties(obj.arrow().arrow().arrow() as *const JSReceiver),
            c"has_fast_properties == obj->HasFastProperties()"
        );
        let _cmp = cmp_eq_impl_object_undefined(
            ReadOnlyRoots::from_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))
            .undefined_value(),
            Object::get_hash(TaggedObject::from_tagged_impl(obj.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(i_isolate()).undefined_value() == Object::GetHash(*obj)");
        let set = Factory::new_ordered_hash_set(Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        OrderedHashSet::add_handle(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), set, DirectHandle::<Object>::from_direct_handle_js_object(obj));
        check_eq_4!(
            has_fast_properties,
            JSReceiver::has_fast_properties(obj.arrow().arrow().arrow() as *const JSReceiver),
            c"has_fast_properties == obj->HasFastProperties()"
        );
        Smi::to_int(Object::get_hash(TaggedObject::from_tagged_impl(obj.deref().base.base)))
    }

    #[inline]
    pub unsafe fn get_property_dictionary_hash(this: *mut Self, obj: DirectHandle<JSObject>) -> i32 {
        BaseNameDictionary::<NameDictionary, NameDictionaryShape>::hash::<
            { BaseNameDictionary::<NameDictionary, NameDictionaryShape>::OBJECT_HASH_INDEX },
        >(JSReceiver::property_dictionary(obj.arrow().arrow().arrow() as *const JSReceiver).arrow()
            as *const BaseNameDictionary<NameDictionary, NameDictionaryShape>)
    }

    #[inline]
    pub unsafe fn get_property_dictionary_length(this: *mut Self, obj: DirectHandle<JSObject>) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            JSReceiver::property_dictionary(obj.arrow().arrow().arrow() as *const JSReceiver).arrow()
                as *const FixedArrayBase,
        ))
    }

    #[inline]
    pub unsafe fn check_is_dictionary_mode_object(this: *mut Self, obj: DirectHandle<JSObject>) {
        check!(
            is_name_dictionary(
                JSReceiver::raw_properties_or_hash(obj.arrow().arrow().arrow() as *const JSReceiver).base
            ),
            c"IsNameDictionary(obj->raw_properties_or_hash())"
        );
    }

    #[inline]
    pub unsafe fn check_fast_object(this: *mut Self, obj: DirectHandle<JSObject>, hash: i32) {
        check!(
            JSReceiver::has_fast_properties(obj.arrow().arrow().arrow() as *const JSReceiver),
            c"obj->HasFastProperties()"
        );
        check!(
            is_property_array(
                JSReceiver::raw_properties_or_hash(obj.arrow().arrow().arrow() as *const JSReceiver).base
            ),
            c"IsPropertyArray(obj->raw_properties_or_hash())"
        );
        let _cmp = cmp_eq_impl_smi_object(
            Smi::from_int(hash),
            Object::get_hash(TaggedObject::from_tagged_impl(obj.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(hash) == Object::GetHash(*obj)");
        check_eq!(
            hash,
            PropertyArray::hash(JSReceiver::property_array(obj.arrow().arrow().arrow() as *const JSReceiver).arrow()),
            c"hash == obj->property_array()->Hash()"
        );
    }

    #[inline]
    pub unsafe fn check_dictionary_object(this: *mut Self, obj: DirectHandle<JSObject>, hash: i32) {
        check!(
            !JSReceiver::has_fast_properties(obj.arrow().arrow().arrow() as *const JSReceiver),
            c"!obj->HasFastProperties()"
        );
        Self::check_is_dictionary_mode_object(this, obj);
        let _cmp = cmp_eq_impl_smi_object(
            Smi::from_int(hash),
            Object::get_hash(TaggedObject::from_tagged_impl(obj.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(hash) == Object::GetHash(*obj)");
        check_eq!(hash, Self::get_property_dictionary_hash(this, obj), c"hash == GetPropertyDictionaryHash(obj)");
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
    type_info: std::ptr::null(),
    slots: HashcodeTestVtable {
        destroy: HashcodeTest::destroy,
        delete: |p0| unsafe {
            HashcodeTest::destroy(p0);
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
pub struct HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest {
    pub base: HashcodeTest,
}

impl HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        check!(
            JSReceiver::has_fast_properties(obj.arrow().arrow().arrow() as *const JSReceiver),
            c"obj->HasFastProperties()"
        );
        let hash = HashcodeTest::add_to_set_and_get_hash(this as *mut HashcodeTest, obj, true);
        let _cmp = cmp_eq_impl_smi_smi(
            Smi::from_int(hash),
            JSReceiver::raw_properties_or_hash(obj.arrow().arrow().arrow() as *const JSReceiver),
        );
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(hash) == obj->raw_properties_or_hash()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddHashCodeToFastObjectWithoutProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    86,
                );
                t_2.live()
            },
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                86,
            ),
            UniquePtrHashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest>>(TestFactoryImplVtable::<HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest>::new_hashcode_test_add_hash_code_to_fast_object_without_properties_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashcodeTest::construct(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITHOUT_PROPERTIES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashcodeTest::destroy(this as *mut HashcodeTest); }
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
    type_info: std::ptr::null(),
    slots: HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTestVtable {
        destroy: HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest::destroy,
        delete: |p0| unsafe {
            HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashcodeTestAddHashCodeToFastObjectWithoutPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest {
    pub base: HashcodeTest,
}

impl HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let source: *const i8 = c" var x = { a: 1};".as_ptr();
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            source,
        );
        let obj = HashcodeTest::get_global(this as *mut HashcodeTest, c"x".as_ptr());
        let _cmp = cmp_eq_impl_smi_fixed_array(
            ReadOnlyRoots::from_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))
            .empty_fixed_array(),
            JSReceiver::raw_properties_or_hash(obj.arrow().arrow().arrow() as *const JSReceiver),
        );
        rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(i_isolate()).empty_fixed_array() == obj->raw_properties_or_hash()");
        let hash = HashcodeTest::add_to_set_and_get_hash(this as *mut HashcodeTest, obj, true);
        let _cmp = cmp_eq_impl_smi_smi(
            Smi::from_int(hash),
            JSReceiver::raw_properties_or_hash(obj.arrow().arrow().arrow() as *const JSReceiver),
        );
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(hash) == obj->raw_properties_or_hash()");
    }
}

pub static HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_IN_OBJECT_PROPERTIES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_hashcode_test_add_hash_code_to_fast_object_with_in_object_properties_test_test_info() {
    *HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_IN_OBJECT_PROPERTIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddHashCodeToFastObjectWithInObjectProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                95,
            ),
            UniquePtrHashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest>>(TestFactoryImplVtable::<HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest>::new_hashcode_test_add_hash_code_to_fast_object_with_in_object_properties_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashcodeTest::construct(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_IN_OBJECT_PROPERTIES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashcodeTest::destroy(this as *mut HashcodeTest); }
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
    type_info: std::ptr::null(),
    slots: HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTestVtable {
        destroy: HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest::destroy,
        delete: |p0| unsafe {
            HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashcodeTestAddHashCodeToFastObjectWithInObjectPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest {
    pub base: HashcodeTest,
}

impl HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        let source: *const i8 = c" var x = {};  x.a = 1; x.b = 2; x.c = 3; x.d = 4; x.e = 5; ".as_ptr();
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            source,
        );
        let obj = HashcodeTest::get_global(this as *mut HashcodeTest, c"x".as_ptr());
        check!(
            JSReceiver::has_fast_properties(obj.arrow().arrow().arrow() as *const JSReceiver),
            c"obj->HasFastProperties()"
        );
        let hash = HashcodeTest::add_to_set_and_get_hash(this as *mut HashcodeTest, obj, true);
        HashcodeTest::check_fast_object(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_PROPERTIES_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hashcode_test_add_hash_code_to_fast_object_with_properties_array_test_test_info() {
    *HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_PROPERTIES_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddHashCodeToFastObjectWithPropertiesArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                107,
            ),
            UniquePtrHashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest>,
                >(TestFactoryImplVtable::<
                    HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest,
                >::new_hashcode_test_add_hash_code_to_fast_object_with_properties_array_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashcodeTest::construct(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HASHCODE_TEST_ADD_HASH_CODE_TO_FAST_OBJECT_WITH_PROPERTIES_ARRAY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashcodeTest::destroy(this as *mut HashcodeTest); }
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
    type_info: std::ptr::null(),
    slots: HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTestVtable {
        destroy: HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest::destroy,
        delete: |p0| unsafe {
            HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashcodeTestAddHashCodeToFastObjectWithPropertiesArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestAddHashCodeToSlowObjectTest {
    pub base: HashcodeTest,
}

impl HashcodeTestAddHashCodeToSlowObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        check!(
            JSReceiver::has_fast_properties(obj.arrow().arrow().arrow() as *const JSReceiver),
            c"obj->HasFastProperties()"
        );
        JSObject::normalize_properties(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), obj, PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES, 0, c"cctest/test-hashcode".as_ptr());
        HashcodeTest::check_is_dictionary_mode_object(this as *mut HashcodeTest, obj);
        let hash = HashcodeTest::add_to_set_and_get_hash(this as *mut HashcodeTest, obj, false);
        HashcodeTest::check_dictionary_object(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HASHCODE_TEST_ADD_HASH_CODE_TO_SLOW_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hashcode_test_add_hash_code_to_slow_object_test_test_info() {
    *HASHCODE_TEST_ADD_HASH_CODE_TO_SLOW_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashcodeTestAddHashCodeToSlowObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddHashCodeToSlowObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    120,
                );
                t_2.live()
            },
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                120,
            ),
            UniquePtrHashcodeTestAddHashCodeToSlowObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashcodeTestAddHashCodeToSlowObjectTest>>(TestFactoryImplVtable::<HashcodeTestAddHashCodeToSlowObjectTest>::new_hashcode_test_add_hash_code_to_slow_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTestAddHashCodeToSlowObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashcodeTest::construct(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HASHCODE_TEST_ADD_HASH_CODE_TO_SLOW_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashcodeTest::destroy(this as *mut HashcodeTest); }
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
    type_info: std::ptr::null(),
    slots: HashcodeTestAddHashCodeToSlowObjectTestVtable {
        destroy: HashcodeTestAddHashCodeToSlowObjectTest::destroy,
        delete: |p0| unsafe {
            HashcodeTestAddHashCodeToSlowObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashcodeTestAddHashCodeToSlowObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest {
    pub base: HashcodeTest,
}

impl HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        let source: *const i8 = c" var x = { }; x.a = 1; x.b = 2; x.c = 3; x.d = 4;".as_ptr();
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            source,
        );
        let obj = HashcodeTest::get_global(this as *mut HashcodeTest, c"x".as_ptr());
        check!(
            JSReceiver::has_fast_properties(obj.arrow().arrow().arrow() as *const JSReceiver),
            c"obj->HasFastProperties()"
        );
        let hash = HashcodeTest::add_to_set_and_get_hash(this as *mut HashcodeTest, obj, true);
        let _cmp = cmp_eq_impl_smi_smi(
            Smi::from_int(hash),
            JSReceiver::raw_properties_or_hash(obj.arrow().arrow().arrow() as *const JSReceiver),
        );
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(hash) == obj->raw_properties_or_hash()");
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut PropertyArray::length(
            JSReceiver::property_array(obj.arrow().arrow().arrow() as *const JSReceiver).arrow(),
        ));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"x.e = 5;".as_ptr(),
        );
        let _cmp = cmp_gt_impl_lhs_u32(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut PropertyArray::length(
                JSReceiver::property_array(obj.arrow().arrow().arrow() as *const JSReceiver).arrow(),
            )),
            length,
        );
        rt::check!(_cmp, v8_fatal, c"obj->property_array()->length().value() > length");
        HashcodeTest::check_fast_object(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HASHCODE_TEST_TRANSITION_FAST_WITH_IN_OBJECT_TO_FAST_WITH_PROPERTY_ARRAY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_hashcode_test_transition_fast_with_in_object_to_fast_with_property_array_test_test_info() {
    *HASHCODE_TEST_TRANSITION_FAST_WITH_IN_OBJECT_TO_FAST_WITH_PROPERTY_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionFastWithInObjectToFastWithPropertyArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    133,
                );
                t_2.live()
            },
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                133,
            ),
            UniquePtrHashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest>>(TestFactoryImplVtable::<HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest>::new_hashcode_test_transition_fast_with_in_object_to_fast_with_property_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashcodeTest::construct(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HASHCODE_TEST_TRANSITION_FAST_WITH_IN_OBJECT_TO_FAST_WITH_PROPERTY_ARRAY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashcodeTest::destroy(this as *mut HashcodeTest); }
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
    type_info: std::ptr::null(),
    slots: HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTestVtable {
        destroy: HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest::destroy,
        delete: |p0| unsafe {
            HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashcodeTestTransitionFastWithInObjectToFastWithPropertyArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestTransitionFastWithPropertyArrayTest {
    pub base: HashcodeTest,
}

impl HashcodeTestTransitionFastWithPropertyArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        let source: *const i8 = c" var x = { }; x.a = 1; x.b = 2; x.c = 3; x.d = 4; x.e = 5; ".as_ptr();
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            source,
        );
        let obj = HashcodeTest::get_global(this as *mut HashcodeTest, c"x".as_ptr());
        check!(
            is_property_array(
                JSReceiver::raw_properties_or_hash(obj.arrow().arrow().arrow() as *const JSReceiver).base
            ),
            c"IsPropertyArray(obj->raw_properties_or_hash())"
        );
        let hash = HashcodeTest::add_to_set_and_get_hash(this as *mut HashcodeTest, obj, true);
        check_eq!(
            hash,
            PropertyArray::hash(JSReceiver::property_array(obj.arrow().arrow().arrow() as *const JSReceiver).arrow()),
            c"hash == obj->property_array()->Hash()"
        );
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut PropertyArray::length(
            JSReceiver::property_array(obj.arrow().arrow().arrow() as *const JSReceiver).arrow(),
        ));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"x.f = 2; x.g = 5; x.h = 2".as_ptr(),
        );
        let _cmp = cmp_gt_impl_lhs_u32(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut PropertyArray::length(
                JSReceiver::property_array(obj.arrow().arrow().arrow() as *const JSReceiver).arrow(),
            )),
            length,
        );
        rt::check!(_cmp, v8_fatal, c"obj->property_array()->length().value() > length");
        HashcodeTest::check_fast_object(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hashcode_test_transition_fast_with_property_array_test_test_info() {
    *HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashcodeTestTransitionFastWithPropertyArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionFastWithPropertyArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                151,
            ),
            UniquePtrHashcodeTestTransitionFastWithPropertyArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashcodeTestTransitionFastWithPropertyArrayTest>>(TestFactoryImplVtable::<HashcodeTestTransitionFastWithPropertyArrayTest>::new_hashcode_test_transition_fast_with_property_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTestTransitionFastWithPropertyArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashcodeTest::construct(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashcodeTest::destroy(this as *mut HashcodeTest); }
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
    type_info: std::ptr::null(),
    slots: HashcodeTestTransitionFastWithPropertyArrayTestVtable {
        destroy: HashcodeTestTransitionFastWithPropertyArrayTest::destroy,
        delete: |p0| unsafe {
            HashcodeTestTransitionFastWithPropertyArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashcodeTestTransitionFastWithPropertyArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestTransitionFastWithPropertyArrayToSlowTest {
    pub base: HashcodeTest,
}

impl HashcodeTestTransitionFastWithPropertyArrayToSlowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let source: *const i8 = c" var x = { }; x.a = 1; x.b = 2; x.c = 3; x.d = 4; x.e = 5; ".as_ptr();
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            source,
        );
        let obj = HashcodeTest::get_global(this as *mut HashcodeTest, c"x".as_ptr());
        check!(
            is_property_array(
                JSReceiver::raw_properties_or_hash(obj.arrow().arrow().arrow() as *const JSReceiver).base
            ),
            c"IsPropertyArray(obj->raw_properties_or_hash())"
        );
        let hash = HashcodeTest::add_to_set_and_get_hash(this as *mut HashcodeTest, obj, true);
        check!(
            is_property_array(
                JSReceiver::raw_properties_or_hash(obj.arrow().arrow().arrow() as *const JSReceiver).base
            ),
            c"IsPropertyArray(obj->raw_properties_or_hash())"
        );
        check_eq!(
            hash,
            PropertyArray::hash(JSReceiver::property_array(obj.arrow().arrow().arrow() as *const JSReceiver).arrow()),
            c"hash == obj->property_array()->Hash()"
        );
        JSObject::normalize_properties(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), obj, PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES, 0, c"cctest/test-hashcode".as_ptr());
        HashcodeTest::check_dictionary_object(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TO_SLOW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hashcode_test_transition_fast_with_property_array_to_slow_test_test_info() {
    *HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TO_SLOW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashcodeTestTransitionFastWithPropertyArrayToSlowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionFastWithPropertyArrayToSlow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                169,
            ),
            UniquePtrHashcodeTestTransitionFastWithPropertyArrayToSlowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashcodeTestTransitionFastWithPropertyArrayToSlowTest>>(TestFactoryImplVtable::<HashcodeTestTransitionFastWithPropertyArrayToSlowTest>::new_hashcode_test_transition_fast_with_property_array_to_slow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTestTransitionFastWithPropertyArrayToSlowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashcodeTest::construct(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HASHCODE_TEST_TRANSITION_FAST_WITH_PROPERTY_ARRAY_TO_SLOW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashcodeTest::destroy(this as *mut HashcodeTest); }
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
    type_info: std::ptr::null(),
    slots: HashcodeTestTransitionFastWithPropertyArrayToSlowTestVtable {
        destroy: HashcodeTestTransitionFastWithPropertyArrayToSlowTest::destroy,
        delete: |p0| unsafe {
            HashcodeTestTransitionFastWithPropertyArrayToSlowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashcodeTestTransitionFastWithPropertyArrayToSlowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestTransitionSlowToSlowTest {
    pub base: HashcodeTest,
}

impl HashcodeTestTransitionSlowToSlowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let source: *const i8 = c" var x = {}; ".as_ptr();
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            source,
        );
        let obj = HashcodeTest::get_global(this as *mut HashcodeTest, c"x".as_ptr());
        JSObject::normalize_properties(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), obj, PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES, 0, c"cctest/test-hashcode".as_ptr());
        HashcodeTest::check_is_dictionary_mode_object(this as *mut HashcodeTest, obj);
        let hash = HashcodeTest::add_to_set_and_get_hash(this as *mut HashcodeTest, obj, false);
        check_eq!(
            hash,
            HashcodeTest::get_property_dictionary_hash(this as *mut HashcodeTest, obj),
            c"hash == GetPropertyDictionaryHash(obj)"
        );
        let length = HashcodeTest::get_property_dictionary_length(this as *mut HashcodeTest, obj);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"for(var i = 0; i < 10; i++) { x['f'+i] = i };".as_ptr(),
        );
        check!(
            HashcodeTest::get_property_dictionary_length(this as *mut HashcodeTest, obj) > length,
            c"GetPropertyDictionaryLength(obj) > length"
        );
        HashcodeTest::check_dictionary_object(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HASHCODE_TEST_TRANSITION_SLOW_TO_SLOW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hashcode_test_transition_slow_to_slow_test_test_info() {
    *HASHCODE_TEST_TRANSITION_SLOW_TO_SLOW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashcodeTestTransitionSlowToSlowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionSlowToSlow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    187,
                );
                t_2.live()
            },
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                187,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                187,
            ),
            UniquePtrHashcodeTestTransitionSlowToSlowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashcodeTestTransitionSlowToSlowTest>>(TestFactoryImplVtable::<HashcodeTestTransitionSlowToSlowTest>::new_hashcode_test_transition_slow_to_slow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTestTransitionSlowToSlowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashcodeTest::construct(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HASHCODE_TEST_TRANSITION_SLOW_TO_SLOW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashcodeTest::destroy(this as *mut HashcodeTest); }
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
    type_info: std::ptr::null(),
    slots: HashcodeTestTransitionSlowToSlowTestVtable {
        destroy: HashcodeTestTransitionSlowToSlowTest::destroy,
        delete: |p0| unsafe {
            HashcodeTestTransitionSlowToSlowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashcodeTestTransitionSlowToSlowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestTransitionSlowToFastWithoutPropertiesTest {
    pub base: HashcodeTest,
}

impl HashcodeTestTransitionSlowToFastWithoutPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::normalize_properties(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), obj, PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES, 0, c"cctest/test-hashcode".as_ptr());
        HashcodeTest::check_is_dictionary_mode_object(this as *mut HashcodeTest, obj);
        let hash = HashcodeTest::add_to_set_and_get_hash(this as *mut HashcodeTest, obj, false);
        check_eq!(
            hash,
            HashcodeTest::get_property_dictionary_hash(this as *mut HashcodeTest, obj),
            c"hash == GetPropertyDictionaryHash(obj)"
        );
        JSObject::migrate_slow_to_fast(obj, 0, c"cctest/test-hashcode".as_ptr());
        let _cmp = cmp_eq_impl_smi_object(
            Smi::from_int(hash),
            Object::get_hash(TaggedObject::from_tagged_impl(obj.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(hash) == Object::GetHash(*obj)");
    }
}

pub static HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITHOUT_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hashcode_test_transition_slow_to_fast_without_properties_test_test_info() {
    *HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITHOUT_PROPERTIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashcodeTestTransitionSlowToFastWithoutPropertiesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionSlowToFastWithoutProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrHashcodeTestTransitionSlowToFastWithoutPropertiesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashcodeTestTransitionSlowToFastWithoutPropertiesTest>>(TestFactoryImplVtable::<HashcodeTestTransitionSlowToFastWithoutPropertiesTest>::new_hashcode_test_transition_slow_to_fast_without_properties_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTestTransitionSlowToFastWithoutPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashcodeTest::construct(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITHOUT_PROPERTIES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashcodeTest::destroy(this as *mut HashcodeTest); }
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
    type_info: std::ptr::null(),
    slots: HashcodeTestTransitionSlowToFastWithoutPropertiesTestVtable {
        destroy: HashcodeTestTransitionSlowToFastWithoutPropertiesTest::destroy,
        delete: |p0| unsafe {
            HashcodeTestTransitionSlowToFastWithoutPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashcodeTestTransitionSlowToFastWithoutPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestTransitionSlowToFastWithPropertyArrayTest {
    pub base: HashcodeTest,
}

impl HashcodeTestTransitionSlowToFastWithPropertyArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        let source: *const i8 =
            c" var x = Object.create(null);  for(var i = 0; i < 10; i++) { x['f'+i] = i }; ".as_ptr();
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            source,
        );
        let obj = HashcodeTest::get_global(this as *mut HashcodeTest, c"x".as_ptr());
        HashcodeTest::check_is_dictionary_mode_object(this as *mut HashcodeTest, obj);
        let hash = HashcodeTest::add_to_set_and_get_hash(this as *mut HashcodeTest, obj, false);
        check_eq!(
            hash,
            HashcodeTest::get_property_dictionary_hash(this as *mut HashcodeTest, obj),
            c"hash == GetPropertyDictionaryHash(obj)"
        );
        JSObject::migrate_slow_to_fast(obj, 0, c"cctest/test-hashcode".as_ptr());
        HashcodeTest::check_fast_object(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITH_PROPERTY_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hashcode_test_transition_slow_to_fast_with_property_array_test_test_info() {
    *HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITH_PROPERTY_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashcodeTestTransitionSlowToFastWithPropertyArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionSlowToFastWithPropertyArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    219,
                );
                t_2.live()
            },
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                219,
            ),
            UniquePtrHashcodeTestTransitionSlowToFastWithPropertyArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashcodeTestTransitionSlowToFastWithPropertyArrayTest>>(TestFactoryImplVtable::<HashcodeTestTransitionSlowToFastWithPropertyArrayTest>::new_hashcode_test_transition_slow_to_fast_with_property_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTestTransitionSlowToFastWithPropertyArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashcodeTest::construct(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HASHCODE_TEST_TRANSITION_SLOW_TO_FAST_WITH_PROPERTY_ARRAY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashcodeTest::destroy(this as *mut HashcodeTest); }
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
    type_info: std::ptr::null(),
    slots: HashcodeTestTransitionSlowToFastWithPropertyArrayTestVtable {
        destroy: HashcodeTestTransitionSlowToFastWithPropertyArrayTest::destroy,
        delete: |p0| unsafe {
            HashcodeTestTransitionSlowToFastWithPropertyArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashcodeTestTransitionSlowToFastWithPropertyArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    let buckets = rt::operator_new(rt::array_size::<i32>(num_buckets as usize, 0)) as *mut i32;
    for i in 0..num_buckets {
        *buckets.offset(i as isize) = 0;
    }
    for i in 0..samples {
        let hash: u32 = rt::known(hash_function)(i as u32, seed);
        let p = buckets.offset(rt::rem(hash, num_buckets as u32) as isize);
        *p = (*p).wrapping_add(1);
    }
    let mut sum_deviation: i32 = 0;
    for i in 0..num_buckets {
        let deviation = (*buckets.offset(i as isize)).wrapping_sub(mean).wrapping_abs();
        sum_deviation = sum_deviation.wrapping_add(deviation.wrapping_mul(deviation));
    }
    if !buckets.is_null() {
        rt::operator_delete(buckets as *mut rt::c_void);
    }
    let variation_coefficient: f64 = rt::math::sqrt(sum_deviation as f64 * 1.0 / num_buckets as f64) / mean as f64;
    rt::printf(
        c"samples: 1 << %2d, buckets: 1 << %2d, var_coeff: %0.3f\n".as_ptr(),
        rt::va!(samples_log2, num_buckets_log2, variation_coefficient),
    );
    let _cmp = cmp_lt_impl(variation_coefficient, max_var);
    rt::check!(_cmp, v8_fatal, c"variation_coefficient < max_var");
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

impl HashcodeTestHalfSipHashQualityTest {
    pub unsafe fn test_body(this: *mut Self) { test_integer_hash_quality(Some(half_sip_hash)); }
}

pub static HASHCODE_TEST_HALF_SIP_HASH_QUALITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hashcode_test_half_sip_hash_quality_test_test_info() {
    *HASHCODE_TEST_HALF_SIP_HASH_QUALITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashcodeTestHalfSipHashQualityTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HalfSipHashQuality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    292,
                );
                t_2.live()
            },
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                292,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                292,
            ),
            UniquePtrHashcodeTestHalfSipHashQualityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashcodeTestHalfSipHashQualityTest>>(TestFactoryImplVtable::<HashcodeTestHalfSipHashQualityTest>::new_hashcode_test_half_sip_hash_quality_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTestHalfSipHashQualityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashcodeTest::construct(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HASHCODE_TEST_HALF_SIP_HASH_QUALITY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashcodeTest::destroy(this as *mut HashcodeTest); }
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
    type_info: std::ptr::null(),
    slots: HashcodeTestHalfSipHashQualityTestVtable {
        destroy: HashcodeTestHalfSipHashQualityTest::destroy,
        delete: |p0| unsafe {
            HashcodeTestHalfSipHashQualityTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashcodeTestHalfSipHashQualityTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTestSeededHashQualityTest {
    pub base: HashcodeTest,
}

impl HashcodeTestSeededHashQualityTest {
    pub unsafe fn test_body(this: *mut Self) { test_integer_hash_quality(Some(seeded_hash)); }
}

pub static HASHCODE_TEST_SEEDED_HASH_QUALITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hashcode_test_seeded_hash_quality_test_test_info() {
    *HASHCODE_TEST_SEEDED_HASH_QUALITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashcodeTestSeededHashQualityTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SeededHashQuality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    296,
                );
                t_2.live()
            },
            get_type_id_hashcode_test(),
            SuiteApiResolver::<HashcodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                296,
            ),
            SuiteApiResolver::<HashcodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                296,
            ),
            UniquePtrHashcodeTestSeededHashQualityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashcodeTestSeededHashQualityTest>>(TestFactoryImplVtable::<HashcodeTestSeededHashQualityTest>::new_hashcode_test_seeded_hash_quality_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTestSeededHashQualityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashcodeTest::construct(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HASHCODE_TEST_SEEDED_HASH_QUALITY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashcodeTest::destroy(this as *mut HashcodeTest); }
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
    type_info: std::ptr::null(),
    slots: HashcodeTestSeededHashQualityTestVtable {
        destroy: HashcodeTestSeededHashQualityTest::destroy,
        delete: |p0| unsafe {
            HashcodeTestSeededHashQualityTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashcodeTestSeededHashQualityTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
