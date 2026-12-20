// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-crbug-1056054-unittest.cc

use crate::lib::memory::{UniquePtrEnumIndexOverflowTestGlobalObjectTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::bit_field::BitField;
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
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumIndexOverflowTestGlobalObjectTest {
    pub base: TestWithNativeContextAndZone,
}

impl EnumIndexOverflowTestGlobalObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let dictionary = DirectHandle::<GlobalDictionary>::with_object(
            JSGlobalObject::global_dictionary(
                Isolate::global_object(TestWithNativeContext::isolate(this as *const TestWithNativeContext))
                    .arrow()
                    .arrow(),
                ACQUIRE_LOAD,
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::set_next_enumeration_index(
            dictionary.arrow().arrow().arrow() as *mut BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>,
            BitField::<u32, 8, 23, u32>::MAX as i32,
        );
        let value = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let name = DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
            TestWithNativeContext::factory(this as *const TestWithNativeContext),
            string_view::of(c"eeeee"),
        ));
        JSObject::add_property(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            DirectHandle::<JSObject>::from_handle_js_global_object(Isolate::global_object(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"EnumIndexOverflowTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"GlobalObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 15)).0, get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".as_ptr(), 15), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".as_ptr(), 15), UniquePtrEnumIndexOverflowTestGlobalObjectTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<EnumIndexOverflowTestGlobalObjectTest>, UniquePtrEnumIndexOverflowTestGlobalObjectTest>(TestFactoryImpl::<EnumIndexOverflowTestGlobalObjectTest>::new_enum_index_overflow_test_global_object_test())).0) as *mut TestFactoryBase)
    };
}

impl EnumIndexOverflowTestGlobalObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = rt::table!(ENUM_INDEX_OVERFLOW_TEST_GLOBAL_OBJECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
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
