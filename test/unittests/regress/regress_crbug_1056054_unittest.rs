// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-crbug-1056054-unittest.cc

use crate::lib::memory::{UniquePtrEnumIndexOverflowTestGlobalObjectTest, allocator, make_unique};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::bit_field::BitFieldU32_8_23;
use crate::src::common::globals::ACQUIRE_LOAD;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::dictionary::{BaseNameDictionary, GlobalDictionary, GlobalDictionaryShape};
use crate::src::objects::js_objects::{JSGlobalObject, JSObject};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context_and_zone;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumIndexOverflowTestGlobalObjectTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl EnumIndexOverflowTestGlobalObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let dictionary = DirectHandle::<GlobalDictionary>::with_object(
            JSGlobalObject::global_dictionary(
                Isolate::global_object(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ))
                .arrow()
                .arrow(),
                ACQUIRE_LOAD,
            ),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
        );
        BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::set_next_enumeration_index(
            dictionary.arrow().arrow().arrow() as *mut BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>,
            BitFieldU32_8_23::MAX as i32,
        );
        let value = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
        );
        let name = DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
            WithInternalIsolateMixinTestWithContext::factory(this as *const WithInternalIsolateMixinTestWithContext),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"eeeee".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ));
        JSObject::add_property(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            DirectHandle::<JSObject>::from_handle_js_global_object(Isolate::global_object(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
            )),
            name,
            value,
            NONE,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEnumIndexOverflowTestGlobalObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EnumIndexOverflowTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GlobalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    15,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".as_ptr(),
                15,
            ),
            UniquePtrEnumIndexOverflowTestGlobalObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EnumIndexOverflowTestGlobalObjectTest>>(TestFactoryImplVtable::<EnumIndexOverflowTestGlobalObjectTest>::new_enum_index_overflow_test_global_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EnumIndexOverflowTestGlobalObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ENUM_INDEX_OVERFLOW_TEST_GLOBAL_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumIndexOverflowTestGlobalObjectTestVtable {
    pub destroy: unsafe fn(*mut EnumIndexOverflowTestGlobalObjectTest),
    pub delete: unsafe fn(*mut EnumIndexOverflowTestGlobalObjectTest),
    pub set_up: unsafe fn(*mut EnumIndexOverflowTestGlobalObjectTest),
    pub tear_down: unsafe fn(*mut EnumIndexOverflowTestGlobalObjectTest),
    pub test_body: unsafe fn(*mut EnumIndexOverflowTestGlobalObjectTest),
    pub setup: unsafe fn(*mut EnumIndexOverflowTestGlobalObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENUM_INDEX_OVERFLOW_TEST_GLOBAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<EnumIndexOverflowTestGlobalObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EnumIndexOverflowTestGlobalObjectTestVtable {
        destroy: EnumIndexOverflowTestGlobalObjectTest::destroy,
        delete: |p0| unsafe {
            EnumIndexOverflowTestGlobalObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EnumIndexOverflowTestGlobalObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
