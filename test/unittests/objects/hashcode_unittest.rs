// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/hashcode-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_349e_f349e, __Cr_unique_ptr_f0b4_df0b4, __Cr_unique_ptr_f278_4f278, make_unique_T_712,
    unique_ptr_15b1, unique_ptr_22b5, unique_ptr_2b63, unique_ptr_43cb, unique_ptr_6439, unique_ptr_b393,
    unique_ptr_b4f0, unique_ptr_be79, unique_ptr_d300,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::copies::base::logging::CmpGTImpl_u32_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::dictionary::{BaseNameDictionary, NameDictionary, NameDictionaryShape};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{IsNameDictionary, IsPropertyArray};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{CLEAR_INOBJECT_PROPERTIES, KEEP_INOBJECT_PROPERTIES, Object};
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::ComputeSeededHash;
use crate::test_::shared::copies::src::base::logging::{CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref, CmpLTImpl_f64_f64};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_6b82, CmpEQImpl_9a16, CmpEQImpl_Tagged_Smi_ref_58df};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_HashcodeTest;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::siphash::halfsiphash::halfsiphash;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest),
    pub delete: unsafe fn(*mut HashcodeTest),
    pub SetUp: unsafe fn(*mut HashcodeTest),
    pub TearDown: unsafe fn(*mut HashcodeTest),
    pub TestBody: unsafe fn(*mut HashcodeTest),
    pub Setup: unsafe fn(*mut HashcodeTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_VTABLE: rt::Const<(rt::VTable<HashcodeTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_vtable {
        destroy: HashcodeTest::dtor,
        delete: |p0| unsafe {
            HashcodeTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const HashcodeTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn GetGlobal_JSObject(this: *mut Self, name: *const i8) -> DirectHandle<JSObject> {
        let str_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
        ));
        let value = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetProperty_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSGlobalObject>(Isolate::global_object(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                )),
                DirectHandle::<Name>::new_T_669::<String_>(str_name),
            )
            .ToHandleChecked(),
        );
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(value, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn AddToSetAndGetHash(this: *mut Self, obj: DirectHandle<JSObject>, has_fast_properties: bool) -> i32 {
        let _cmp = CmpEQImpl_bool_bool(
            has_fast_properties,
            JSReceiver::HasFastProperties(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"has_fast_properties == obj->HasFastProperties()");
        let _cmp = CmpEQImpl_6b82(
            ReadOnlyRoots::new_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))
            .undefined_value(),
            Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(obj.internal_op_deref_const_6bcd5().base.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(i_isolate()).undefined_value() == Object::GetHash(*obj)");
        let set = Factory::NewOrderedHashSet(Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        OrderedHashSet::Add_Handle(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            set,
            DirectHandle::<Object>::new_T_669::<JSObject>(obj),
        );
        let _cmp = CmpEQImpl_bool_bool(
            has_fast_properties,
            JSReceiver::HasFastProperties(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"has_fast_properties == obj->HasFastProperties()");
        Smi::ToInt(Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(
            obj.internal_op_deref_const_6bcd5().base.base,
        )))
    }

    #[inline]
    pub unsafe fn GetPropertyDictionaryHash(this: *mut Self, obj: DirectHandle<JSObject>) -> i32 {
        BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Hash::<
            { BaseNameDictionary::<NameDictionary, NameDictionaryShape>::internal_kObjectHashIndex_7dd9c },
        >(
            JSReceiver::property_dictionary(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            )
            .op_arrow() as *const BaseNameDictionary<NameDictionary, NameDictionaryShape>,
        )
    }

    #[inline]
    pub unsafe fn GetPropertyDictionaryLength(this: *mut Self, obj: DirectHandle<JSObject>) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            JSReceiver::property_dictionary(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            )
            .op_arrow() as *const FixedArrayBase,
        ))
    }

    #[inline]
    pub unsafe fn CheckIsDictionaryModeObject(this: *mut Self, obj: DirectHandle<JSObject>) {
        rt::check!(
            IsNameDictionary(
                JSReceiver::raw_properties_or_hash(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .base
            ),
            V8_Fatal,
            c"IsNameDictionary(obj->raw_properties_or_hash())"
        );
    }

    #[inline]
    pub unsafe fn CheckFastObject(this: *mut Self, obj: DirectHandle<JSObject>, hash: i32) {
        rt::check!(
            JSReceiver::HasFastProperties(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            V8_Fatal,
            c"obj->HasFastProperties()"
        );
        rt::check!(
            IsPropertyArray(
                JSReceiver::raw_properties_or_hash(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .base
            ),
            V8_Fatal,
            c"IsPropertyArray(obj->raw_properties_or_hash())"
        );
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(hash),
            Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(obj.internal_op_deref_const_6bcd5().base.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(hash) == Object::GetHash(*obj)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            hash,
            PropertyArray::Hash(
                JSReceiver::property_array(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"hash == obj->property_array()->Hash()");
    }

    #[inline]
    pub unsafe fn CheckDictionaryObject(this: *mut Self, obj: DirectHandle<JSObject>, hash: i32) {
        rt::check!(
            !JSReceiver::HasFastProperties(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            V8_Fatal,
            c"!obj->HasFastProperties()"
        );
        Self::CheckIsDictionaryModeObject(this, obj);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(hash),
            Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(obj.internal_op_deref_const_6bcd5().base.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(hash) == Object::GetHash(*obj)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(hash, Self::GetPropertyDictionaryHash(this, obj));
        rt::check!(_cmp, V8_Fatal, c"hash == GetPropertyDictionaryHash(obj)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test {
    pub base: HashcodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test),
    pub delete: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test),
    pub SetUp: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test),
    pub TearDown: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test),
    pub TestBody: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test),
    pub Setup: unsafe fn(
        *mut HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test_VTABLE: rt::Const<(
    rt::VTable<HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test_vtable {
        destroy: HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test::dtor,
        delete: |p0| unsafe {
            HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashcodeTest::ctor(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        rt::check!(
            JSReceiver::HasFastProperties(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            V8_Fatal,
            c"obj->HasFastProperties()"
        );
        let hash = HashcodeTest::AddToSetAndGetHash(this as *mut HashcodeTest, obj, true);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_58df(
            Smi::FromInt(hash),
            JSReceiver::raw_properties_or_hash(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(hash) == obj->raw_properties_or_hash()");
    }
}

pub static HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test_test_info_() {
    *HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2b63);
        string::ctor_0(t_1.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddHashCodeToFastObjectWithoutProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HashcodeTest(),
            SuiteApiResolver::<HashcodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver::<HashcodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                86,
            ),
            unique_ptr_2b63::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test>,
                >(TestFactoryImpl::<
                    HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test,
                >::internal_new_21d9c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTest_AddHashCodeToFastObjectWithoutProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashcodeTest::dtor(this as *mut HashcodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test {
    pub base: HashcodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test),
    pub delete: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test),
    pub SetUp: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test),
    pub TearDown: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test),
    pub TestBody: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test),
    pub Setup: unsafe fn(
        *mut HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test_VTABLE: rt::Const<(
    rt::VTable<HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test_vtable {
        destroy: HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test::dtor,
        delete: |p0| unsafe {
            HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashcodeTest::ctor(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let source: *const i8 = c" var x = { a: 1};".as_ptr();
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
        );
        let obj = HashcodeTest::GetGlobal_JSObject(this as *mut HashcodeTest, c"x".as_ptr());
        let _cmp = CmpEQImpl_9a16(
            ReadOnlyRoots::new_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))
            .empty_fixed_array(),
            JSReceiver::raw_properties_or_hash(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(i_isolate()).empty_fixed_array() == obj->raw_properties_or_hash()");
        let hash = HashcodeTest::AddToSetAndGetHash(this as *mut HashcodeTest, obj, true);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_58df(
            Smi::FromInt(hash),
            JSReceiver::raw_properties_or_hash(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(hash) == obj->raw_properties_or_hash()");
    }
}

pub static HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test_test_info_() {
    *HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_43cb);
        string::ctor_0(t_1.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddHashCodeToFastObjectWithInObjectProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HashcodeTest(),
            SuiteApiResolver::<HashcodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<HashcodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                95,
            ),
            unique_ptr_43cb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test>,
                >(TestFactoryImpl::<
                    HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test,
                >::internal_new_807dd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTest_AddHashCodeToFastObjectWithInObjectProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashcodeTest::dtor(this as *mut HashcodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test {
    pub base: HashcodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test),
    pub delete: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test),
    pub SetUp: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test),
    pub TearDown: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test),
    pub TestBody: unsafe fn(*mut HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test),
    pub Setup: unsafe fn(
        *mut HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test_VTABLE: rt::Const<(
    rt::VTable<HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test_vtable {
        destroy: HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test::dtor,
        delete: |p0| unsafe {
            HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashcodeTest::ctor(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let source: *const i8 = c" var x = {};  x.a = 1; x.b = 2; x.c = 3; x.d = 4; x.e = 5; ".as_ptr();
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
        );
        let obj = HashcodeTest::GetGlobal_JSObject(this as *mut HashcodeTest, c"x".as_ptr());
        rt::check!(
            JSReceiver::HasFastProperties(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            V8_Fatal,
            c"obj->HasFastProperties()"
        );
        let hash = HashcodeTest::AddToSetAndGetHash(this as *mut HashcodeTest, obj, true);
        HashcodeTest::CheckFastObject(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test_test_info_() {
    *HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_22b5);
        string::ctor_0(t_1.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddHashCodeToFastObjectWithPropertiesArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HashcodeTest(),
            SuiteApiResolver::<HashcodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<HashcodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                107,
            ),
            unique_ptr_22b5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test>,
                >(TestFactoryImpl::<
                    HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test,
                >::internal_new_b2dc0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTest_AddHashCodeToFastObjectWithPropertiesArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashcodeTest::dtor(this as *mut HashcodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_AddHashCodeToSlowObject_Test {
    pub base: HashcodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_AddHashCodeToSlowObject_Test_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest_AddHashCodeToSlowObject_Test),
    pub delete: unsafe fn(*mut HashcodeTest_AddHashCodeToSlowObject_Test),
    pub SetUp: unsafe fn(*mut HashcodeTest_AddHashCodeToSlowObject_Test),
    pub TearDown: unsafe fn(*mut HashcodeTest_AddHashCodeToSlowObject_Test),
    pub TestBody: unsafe fn(*mut HashcodeTest_AddHashCodeToSlowObject_Test),
    pub Setup: unsafe fn(*mut HashcodeTest_AddHashCodeToSlowObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_AddHashCodeToSlowObject_Test_VTABLE: rt::Const<(
    rt::VTable<HashcodeTest_AddHashCodeToSlowObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_AddHashCodeToSlowObject_Test_vtable {
        destroy: HashcodeTest_AddHashCodeToSlowObject_Test::dtor,
        delete: |p0| unsafe {
            HashcodeTest_AddHashCodeToSlowObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashcodeTest_AddHashCodeToSlowObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest_AddHashCodeToSlowObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashcodeTest::ctor(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HashcodeTest_AddHashCodeToSlowObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        rt::check!(
            JSReceiver::HasFastProperties(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            V8_Fatal,
            c"obj->HasFastProperties()"
        );
        JSObject::NormalizeProperties(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            obj,
            CLEAR_INOBJECT_PROPERTIES,
            0,
            c"cctest/test-hashcode".as_ptr(),
        );
        HashcodeTest::CheckIsDictionaryModeObject(this as *mut HashcodeTest, obj);
        let hash = HashcodeTest::AddToSetAndGetHash(this as *mut HashcodeTest, obj, false);
        HashcodeTest::CheckDictionaryObject(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HashcodeTest_AddHashCodeToSlowObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HashcodeTest_AddHashCodeToSlowObject_Test_test_info_() {
    *HashcodeTest_AddHashCodeToSlowObject_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b4f0);
            string::ctor_0(t_1.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AddHashCodeToSlowObject".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_HashcodeTest(),
                SuiteApiResolver::<HashcodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                    120,
                ),
                SuiteApiResolver::<HashcodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                    120,
                ),
                unique_ptr_b4f0::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HashcodeTest_AddHashCodeToSlowObject_Test>>(
                        TestFactoryImpl::<HashcodeTest_AddHashCodeToSlowObject_Test>::internal_new_3b0a1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HashcodeTest_AddHashCodeToSlowObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashcodeTest::dtor(this as *mut HashcodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test {
    pub base: HashcodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test),
    pub delete: unsafe fn(*mut HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test),
    pub SetUp: unsafe fn(*mut HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test),
    pub TearDown: unsafe fn(*mut HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test),
    pub TestBody: unsafe fn(*mut HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test),
    pub Setup: unsafe fn(
        *mut HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test_VTABLE: rt::Const<(
    rt::VTable<HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test_vtable {
        destroy: HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test::dtor,
        delete: |p0| unsafe {
            HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashcodeTest::ctor(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let source: *const i8 = c" var x = { }; x.a = 1; x.b = 2; x.c = 3; x.d = 4;".as_ptr();
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
        );
        let obj = HashcodeTest::GetGlobal_JSObject(this as *mut HashcodeTest, c"x".as_ptr());
        rt::check!(
            JSReceiver::HasFastProperties(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            V8_Fatal,
            c"obj->HasFastProperties()"
        );
        let hash = HashcodeTest::AddToSetAndGetHash(this as *mut HashcodeTest, obj, true);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_58df(
            Smi::FromInt(hash),
            JSReceiver::raw_properties_or_hash(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(hash) == obj->raw_properties_or_hash()");
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length(
            JSReceiver::property_array(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver)
                .op_arrow(),
        ));
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"x.e = 5;".as_ptr(),
        );
        let _cmp = CmpGTImpl_u32_u32(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length(
                JSReceiver::property_array(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .op_arrow(),
            )),
            length,
        );
        rt::check!(_cmp, V8_Fatal, c"obj->property_array()->length().value() > length");
        HashcodeTest::CheckFastObject(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test_test_info_() {
    *HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_349e_f349e);
        string::ctor_0(t_1.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionFastWithInObjectToFastWithPropertyArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HashcodeTest(),
            SuiteApiResolver::<HashcodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<HashcodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                133,
            ),
            __Cr_unique_ptr_349e_f349e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test>,
                >(TestFactoryImpl::<
                    HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test,
                >::internal_new_ea575());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTest_TransitionFastWithInObjectToFastWithPropertyArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashcodeTest::dtor(this as *mut HashcodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_TransitionFastWithPropertyArray_Test {
    pub base: HashcodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_TransitionFastWithPropertyArray_Test_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest_TransitionFastWithPropertyArray_Test),
    pub delete: unsafe fn(*mut HashcodeTest_TransitionFastWithPropertyArray_Test),
    pub SetUp: unsafe fn(*mut HashcodeTest_TransitionFastWithPropertyArray_Test),
    pub TearDown: unsafe fn(*mut HashcodeTest_TransitionFastWithPropertyArray_Test),
    pub TestBody: unsafe fn(*mut HashcodeTest_TransitionFastWithPropertyArray_Test),
    pub Setup:
        unsafe fn(*mut HashcodeTest_TransitionFastWithPropertyArray_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_TransitionFastWithPropertyArray_Test_VTABLE: rt::Const<(
    rt::VTable<HashcodeTest_TransitionFastWithPropertyArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_TransitionFastWithPropertyArray_Test_vtable {
        destroy: HashcodeTest_TransitionFastWithPropertyArray_Test::dtor,
        delete: |p0| unsafe {
            HashcodeTest_TransitionFastWithPropertyArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashcodeTest_TransitionFastWithPropertyArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest_TransitionFastWithPropertyArray_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashcodeTest::ctor(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HashcodeTest_TransitionFastWithPropertyArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let source: *const i8 = c" var x = { }; x.a = 1; x.b = 2; x.c = 3; x.d = 4; x.e = 5; ".as_ptr();
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
        );
        let obj = HashcodeTest::GetGlobal_JSObject(this as *mut HashcodeTest, c"x".as_ptr());
        rt::check!(
            IsPropertyArray(
                JSReceiver::raw_properties_or_hash(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .base
            ),
            V8_Fatal,
            c"IsPropertyArray(obj->raw_properties_or_hash())"
        );
        let hash = HashcodeTest::AddToSetAndGetHash(this as *mut HashcodeTest, obj, true);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            hash,
            PropertyArray::Hash(
                JSReceiver::property_array(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"hash == obj->property_array()->Hash()");
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length(
            JSReceiver::property_array(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver)
                .op_arrow(),
        ));
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"x.f = 2; x.g = 5; x.h = 2".as_ptr(),
        );
        let _cmp = CmpGTImpl_u32_u32(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length(
                JSReceiver::property_array(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .op_arrow(),
            )),
            length,
        );
        rt::check!(_cmp, V8_Fatal, c"obj->property_array()->length().value() > length");
        HashcodeTest::CheckFastObject(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HashcodeTest_TransitionFastWithPropertyArray_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HashcodeTest_TransitionFastWithPropertyArray_Test_test_info_() {
    *HashcodeTest_TransitionFastWithPropertyArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d300);
        string::ctor_0(t_1.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionFastWithPropertyArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HashcodeTest(),
            SuiteApiResolver::<HashcodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver::<HashcodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                151,
            ),
            unique_ptr_d300::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HashcodeTest_TransitionFastWithPropertyArray_Test>>(
                    TestFactoryImpl::<HashcodeTest_TransitionFastWithPropertyArray_Test>::internal_new_e5144(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTest_TransitionFastWithPropertyArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashcodeTest::dtor(this as *mut HashcodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test {
    pub base: HashcodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test),
    pub delete: unsafe fn(*mut HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test),
    pub SetUp: unsafe fn(*mut HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test),
    pub TearDown: unsafe fn(*mut HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test),
    pub TestBody: unsafe fn(*mut HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test),
    pub Setup: unsafe fn(
        *mut HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test_VTABLE: rt::Const<(
    rt::VTable<HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test_vtable {
        destroy: HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test::dtor,
        delete: |p0| unsafe {
            HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashcodeTest::ctor(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let source: *const i8 = c" var x = { }; x.a = 1; x.b = 2; x.c = 3; x.d = 4; x.e = 5; ".as_ptr();
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
        );
        let obj = HashcodeTest::GetGlobal_JSObject(this as *mut HashcodeTest, c"x".as_ptr());
        rt::check!(
            IsPropertyArray(
                JSReceiver::raw_properties_or_hash(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .base
            ),
            V8_Fatal,
            c"IsPropertyArray(obj->raw_properties_or_hash())"
        );
        let hash = HashcodeTest::AddToSetAndGetHash(this as *mut HashcodeTest, obj, true);
        rt::check!(
            IsPropertyArray(
                JSReceiver::raw_properties_or_hash(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .base
            ),
            V8_Fatal,
            c"IsPropertyArray(obj->raw_properties_or_hash())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            hash,
            PropertyArray::Hash(
                JSReceiver::property_array(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                )
                .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"hash == obj->property_array()->Hash()");
        JSObject::NormalizeProperties(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            obj,
            KEEP_INOBJECT_PROPERTIES,
            0,
            c"cctest/test-hashcode".as_ptr(),
        );
        HashcodeTest::CheckDictionaryObject(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test_test_info_() {
    *HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b393);
        string::ctor_0(t_1.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionFastWithPropertyArrayToSlow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HashcodeTest(),
            SuiteApiResolver::<HashcodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver::<HashcodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                169,
            ),
            unique_ptr_b393::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test>>(
                    TestFactoryImpl::<HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test>::internal_new_5ae84(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTest_TransitionFastWithPropertyArrayToSlow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashcodeTest::dtor(this as *mut HashcodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_TransitionSlowToSlow_Test {
    pub base: HashcodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_TransitionSlowToSlow_Test_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest_TransitionSlowToSlow_Test),
    pub delete: unsafe fn(*mut HashcodeTest_TransitionSlowToSlow_Test),
    pub SetUp: unsafe fn(*mut HashcodeTest_TransitionSlowToSlow_Test),
    pub TearDown: unsafe fn(*mut HashcodeTest_TransitionSlowToSlow_Test),
    pub TestBody: unsafe fn(*mut HashcodeTest_TransitionSlowToSlow_Test),
    pub Setup: unsafe fn(*mut HashcodeTest_TransitionSlowToSlow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_TransitionSlowToSlow_Test_VTABLE: rt::Const<(
    rt::VTable<HashcodeTest_TransitionSlowToSlow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_TransitionSlowToSlow_Test_vtable {
        destroy: HashcodeTest_TransitionSlowToSlow_Test::dtor,
        delete: |p0| unsafe {
            HashcodeTest_TransitionSlowToSlow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashcodeTest_TransitionSlowToSlow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest_TransitionSlowToSlow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashcodeTest::ctor(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HashcodeTest_TransitionSlowToSlow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let source: *const i8 = c" var x = {}; ".as_ptr();
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
        );
        let obj = HashcodeTest::GetGlobal_JSObject(this as *mut HashcodeTest, c"x".as_ptr());
        JSObject::NormalizeProperties(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            obj,
            CLEAR_INOBJECT_PROPERTIES,
            0,
            c"cctest/test-hashcode".as_ptr(),
        );
        HashcodeTest::CheckIsDictionaryModeObject(this as *mut HashcodeTest, obj);
        let hash = HashcodeTest::AddToSetAndGetHash(this as *mut HashcodeTest, obj, false);
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(hash, HashcodeTest::GetPropertyDictionaryHash(this as *mut HashcodeTest, obj));
        rt::check!(_cmp, V8_Fatal, c"hash == GetPropertyDictionaryHash(obj)");
        let length = HashcodeTest::GetPropertyDictionaryLength(this as *mut HashcodeTest, obj);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"for(var i = 0; i < 10; i++) { x['f'+i] = i };".as_ptr(),
        );
        rt::check!(
            HashcodeTest::GetPropertyDictionaryLength(this as *mut HashcodeTest, obj) > length,
            V8_Fatal,
            c"GetPropertyDictionaryLength(obj) > length"
        );
        HashcodeTest::CheckDictionaryObject(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HashcodeTest_TransitionSlowToSlow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HashcodeTest_TransitionSlowToSlow_Test_test_info_() {
    *HashcodeTest_TransitionSlowToSlow_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6439);
            string::ctor_0(t_1.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TransitionSlowToSlow".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_HashcodeTest(),
                SuiteApiResolver::<HashcodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                    187,
                ),
                SuiteApiResolver::<HashcodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                    187,
                ),
                unique_ptr_6439::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HashcodeTest_TransitionSlowToSlow_Test>>(
                        TestFactoryImpl::<HashcodeTest_TransitionSlowToSlow_Test>::internal_new_0b7be(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HashcodeTest_TransitionSlowToSlow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashcodeTest::dtor(this as *mut HashcodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_TransitionSlowToFastWithoutProperties_Test {
    pub base: HashcodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_TransitionSlowToFastWithoutProperties_Test_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest_TransitionSlowToFastWithoutProperties_Test),
    pub delete: unsafe fn(*mut HashcodeTest_TransitionSlowToFastWithoutProperties_Test),
    pub SetUp: unsafe fn(*mut HashcodeTest_TransitionSlowToFastWithoutProperties_Test),
    pub TearDown: unsafe fn(*mut HashcodeTest_TransitionSlowToFastWithoutProperties_Test),
    pub TestBody: unsafe fn(*mut HashcodeTest_TransitionSlowToFastWithoutProperties_Test),
    pub Setup: unsafe fn(
        *mut HashcodeTest_TransitionSlowToFastWithoutProperties_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_TransitionSlowToFastWithoutProperties_Test_VTABLE: rt::Const<(
    rt::VTable<HashcodeTest_TransitionSlowToFastWithoutProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_TransitionSlowToFastWithoutProperties_Test_vtable {
        destroy: HashcodeTest_TransitionSlowToFastWithoutProperties_Test::dtor,
        delete: |p0| unsafe {
            HashcodeTest_TransitionSlowToFastWithoutProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashcodeTest_TransitionSlowToFastWithoutProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest_TransitionSlowToFastWithoutProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashcodeTest::ctor(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HashcodeTest_TransitionSlowToFastWithoutProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::NormalizeProperties(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            obj,
            CLEAR_INOBJECT_PROPERTIES,
            0,
            c"cctest/test-hashcode".as_ptr(),
        );
        HashcodeTest::CheckIsDictionaryModeObject(this as *mut HashcodeTest, obj);
        let hash = HashcodeTest::AddToSetAndGetHash(this as *mut HashcodeTest, obj, false);
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(hash, HashcodeTest::GetPropertyDictionaryHash(this as *mut HashcodeTest, obj));
        rt::check!(_cmp, V8_Fatal, c"hash == GetPropertyDictionaryHash(obj)");
        JSObject::MigrateSlowToFast(obj, 0, c"cctest/test-hashcode".as_ptr());
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(hash),
            Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(obj.internal_op_deref_const_6bcd5().base.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(hash) == Object::GetHash(*obj)");
    }
}

pub static HashcodeTest_TransitionSlowToFastWithoutProperties_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HashcodeTest_TransitionSlowToFastWithoutProperties_Test_test_info_() {
    *HashcodeTest_TransitionSlowToFastWithoutProperties_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_be79);
        string::ctor_0(t_1.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionSlowToFastWithoutProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HashcodeTest(),
            SuiteApiResolver::<HashcodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<HashcodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_be79::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HashcodeTest_TransitionSlowToFastWithoutProperties_Test>>(
                    TestFactoryImpl::<HashcodeTest_TransitionSlowToFastWithoutProperties_Test>::internal_new_e40cf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTest_TransitionSlowToFastWithoutProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashcodeTest::dtor(this as *mut HashcodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_TransitionSlowToFastWithPropertyArray_Test {
    pub base: HashcodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_TransitionSlowToFastWithPropertyArray_Test_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest_TransitionSlowToFastWithPropertyArray_Test),
    pub delete: unsafe fn(*mut HashcodeTest_TransitionSlowToFastWithPropertyArray_Test),
    pub SetUp: unsafe fn(*mut HashcodeTest_TransitionSlowToFastWithPropertyArray_Test),
    pub TearDown: unsafe fn(*mut HashcodeTest_TransitionSlowToFastWithPropertyArray_Test),
    pub TestBody: unsafe fn(*mut HashcodeTest_TransitionSlowToFastWithPropertyArray_Test),
    pub Setup: unsafe fn(
        *mut HashcodeTest_TransitionSlowToFastWithPropertyArray_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_TransitionSlowToFastWithPropertyArray_Test_VTABLE: rt::Const<(
    rt::VTable<HashcodeTest_TransitionSlowToFastWithPropertyArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_TransitionSlowToFastWithPropertyArray_Test_vtable {
        destroy: HashcodeTest_TransitionSlowToFastWithPropertyArray_Test::dtor,
        delete: |p0| unsafe {
            HashcodeTest_TransitionSlowToFastWithPropertyArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashcodeTest_TransitionSlowToFastWithPropertyArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest_TransitionSlowToFastWithPropertyArray_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashcodeTest::ctor(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HashcodeTest_TransitionSlowToFastWithPropertyArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let source: *const i8 =
            c" var x = Object.create(null);  for(var i = 0; i < 10; i++) { x['f'+i] = i }; ".as_ptr();
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
        );
        let obj = HashcodeTest::GetGlobal_JSObject(this as *mut HashcodeTest, c"x".as_ptr());
        HashcodeTest::CheckIsDictionaryModeObject(this as *mut HashcodeTest, obj);
        let hash = HashcodeTest::AddToSetAndGetHash(this as *mut HashcodeTest, obj, false);
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(hash, HashcodeTest::GetPropertyDictionaryHash(this as *mut HashcodeTest, obj));
        rt::check!(_cmp, V8_Fatal, c"hash == GetPropertyDictionaryHash(obj)");
        JSObject::MigrateSlowToFast(obj, 0, c"cctest/test-hashcode".as_ptr());
        HashcodeTest::CheckFastObject(this as *mut HashcodeTest, obj, hash);
    }
}

pub static HashcodeTest_TransitionSlowToFastWithPropertyArray_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HashcodeTest_TransitionSlowToFastWithPropertyArray_Test_test_info_() {
    *HashcodeTest_TransitionSlowToFastWithPropertyArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_15b1);
        string::ctor_0(t_1.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionSlowToFastWithPropertyArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HashcodeTest(),
            SuiteApiResolver::<HashcodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<HashcodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                219,
            ),
            unique_ptr_15b1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HashcodeTest_TransitionSlowToFastWithPropertyArray_Test>>(
                    TestFactoryImpl::<HashcodeTest_TransitionSlowToFastWithPropertyArray_Test>::internal_new_87eb5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTest_TransitionSlowToFastWithPropertyArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashcodeTest::dtor(this as *mut HashcodeTest); }
}

pub unsafe fn TestIntegerHashQuality_i32(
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
        let p_2 = buckets.offset(rt::rem(hash, num_buckets as u32) as isize);
        *p_2 = (*p_2).wrapping_add(1);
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
    let _cmp = CmpLTImpl_f64_f64(variation_coefficient, max_var);
    rt::check!(_cmp, V8_Fatal, c"variation_coefficient < max_var");
}

pub unsafe fn HalfSipHash(key: u32, seed: usize) -> u32 { halfsiphash(key, seed) }

pub unsafe fn SeededHash(key: u32, seed: usize) -> u32 { ComputeSeededHash(key, seed) }

pub unsafe fn TestIntegerHashQuality(hash_function: Option<unsafe fn(u32, usize) -> u32>) {
    TestIntegerHashQuality_i32(17, 13, 0x123456789ABCDEF, 0.4, hash_function);
    TestIntegerHashQuality_i32(16, 12, 0x123456789ABCDEF, 0.4, hash_function);
    TestIntegerHashQuality_i32(15, 11, 0xFEDCBA987654321, 0.4, hash_function);
    TestIntegerHashQuality_i32(14, 10, 0xFEDCBA987654321, 0.4, hash_function);
    TestIntegerHashQuality_i32(13, 9, 1, 0.4, hash_function);
    TestIntegerHashQuality_i32(12, 8, 1, 0.4, hash_function);
    TestIntegerHashQuality_i32(17, 10, 0x123456789ABCDEF, 0.2, hash_function);
    TestIntegerHashQuality_i32(16, 9, 0x123456789ABCDEF, 0.2, hash_function);
    TestIntegerHashQuality_i32(15, 8, 0xFEDCBA987654321, 0.2, hash_function);
    TestIntegerHashQuality_i32(14, 7, 0xFEDCBA987654321, 0.2, hash_function);
    TestIntegerHashQuality_i32(13, 6, 1, 0.2, hash_function);
    TestIntegerHashQuality_i32(12, 5, 1, 0.2, hash_function);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_HalfSipHashQuality_Test {
    pub base: HashcodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_HalfSipHashQuality_Test_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest_HalfSipHashQuality_Test),
    pub delete: unsafe fn(*mut HashcodeTest_HalfSipHashQuality_Test),
    pub SetUp: unsafe fn(*mut HashcodeTest_HalfSipHashQuality_Test),
    pub TearDown: unsafe fn(*mut HashcodeTest_HalfSipHashQuality_Test),
    pub TestBody: unsafe fn(*mut HashcodeTest_HalfSipHashQuality_Test),
    pub Setup: unsafe fn(*mut HashcodeTest_HalfSipHashQuality_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_HalfSipHashQuality_Test_VTABLE: rt::Const<(
    rt::VTable<HashcodeTest_HalfSipHashQuality_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_HalfSipHashQuality_Test_vtable {
        destroy: HashcodeTest_HalfSipHashQuality_Test::dtor,
        delete: |p0| unsafe {
            HashcodeTest_HalfSipHashQuality_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashcodeTest_HalfSipHashQuality_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest_HalfSipHashQuality_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashcodeTest::ctor(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HashcodeTest_HalfSipHashQuality_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { TestIntegerHashQuality(Some(HalfSipHash)); }
}

pub static HashcodeTest_HalfSipHashQuality_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HashcodeTest_HalfSipHashQuality_Test_test_info_() {
    *HashcodeTest_HalfSipHashQuality_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f278_4f278);
        string::ctor_0(t_1.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HalfSipHashQuality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HashcodeTest(),
            SuiteApiResolver::<HashcodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                292,
            ),
            SuiteApiResolver::<HashcodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                292,
            ),
            __Cr_unique_ptr_f278_4f278::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<HashcodeTest_HalfSipHashQuality_Test>>(TestFactoryImpl::<
                        HashcodeTest_HalfSipHashQuality_Test,
                    >::internal_new_a2287(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTest_HalfSipHashQuality_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashcodeTest::dtor(this as *mut HashcodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_SeededHashQuality_Test {
    pub base: HashcodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashcodeTest_SeededHashQuality_Test_vtable {
    pub destroy: unsafe fn(*mut HashcodeTest_SeededHashQuality_Test),
    pub delete: unsafe fn(*mut HashcodeTest_SeededHashQuality_Test),
    pub SetUp: unsafe fn(*mut HashcodeTest_SeededHashQuality_Test),
    pub TearDown: unsafe fn(*mut HashcodeTest_SeededHashQuality_Test),
    pub TestBody: unsafe fn(*mut HashcodeTest_SeededHashQuality_Test),
    pub Setup: unsafe fn(*mut HashcodeTest_SeededHashQuality_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashcodeTest_SeededHashQuality_Test_VTABLE: rt::Const<(
    rt::VTable<HashcodeTest_SeededHashQuality_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashcodeTest_SeededHashQuality_Test_vtable {
        destroy: HashcodeTest_SeededHashQuality_Test::dtor,
        delete: |p0| unsafe {
            HashcodeTest_SeededHashQuality_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashcodeTest_SeededHashQuality_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashcodeTest_SeededHashQuality_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashcodeTest::ctor(this as *mut HashcodeTest);
        *(this as *mut *const rt::Table) =
            &raw const HashcodeTest_SeededHashQuality_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { TestIntegerHashQuality(Some(SeededHash)); }
}

pub static HashcodeTest_SeededHashQuality_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HashcodeTest_SeededHashQuality_Test_test_info_() {
    *HashcodeTest_SeededHashQuality_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f0b4_df0b4);
        string::ctor_0(t_1.p(), c"HashcodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SeededHashQuality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_HashcodeTest(),
            SuiteApiResolver::<HashcodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                296,
            ),
            SuiteApiResolver::<HashcodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/hashcode-unittest.cc".as_ptr(),
                296,
            ),
            __Cr_unique_ptr_f0b4_df0b4::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<HashcodeTest_SeededHashQuality_Test>>(TestFactoryImpl::<
                        HashcodeTest_SeededHashQuality_Test,
                    >::internal_new_8ff75(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashcodeTest_SeededHashQuality_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashcodeTest::dtor(this as *mut HashcodeTest); }
}
