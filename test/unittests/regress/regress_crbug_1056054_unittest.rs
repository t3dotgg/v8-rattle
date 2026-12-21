// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-crbug-1056054-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrEnumIndexOverflowTestGlobalObjectTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::bit_field::BitField;
use crate::src::common::globals::ACQUIRE_LOAD;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::dictionary::GlobalDictionary;
use crate::src::objects::js_objects::JSObject;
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
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumIndexOverflowTestGlobalObjectTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(EnumIndexOverflowTestGlobalObjectTest, base: TestWithNativeContextAndZone);

impl EnumIndexOverflowTestGlobalObjectTest {
    pub unsafe fn test_body(&self) {
        let dictionary = <DirectHandle<GlobalDictionary>>::with_object(
            TestWithNativeContext::isolate(self).global_object().global_dictionary(ACQUIRE_LOAD),
            TestWithNativeContext::isolate(self),
        );
        dictionary.set_next_enumeration_index(BitField::<u32, 8, 23, u32>::MAX as i32);
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            TestWithNativeContext::isolate(self),
        );
        let name = <DirectHandle<Name>>::from_handle_string(
            TestWithNativeContext::factory(self).internalize_utf8_string(string_view::of(c"eeeee")),
        );
        JSObject::add_property(
            TestWithNativeContext::isolate(self),
            DirectHandle::from_handle_js_global_object(TestWithNativeContext::isolate(self).global_object()),
            name,
            value,
            NONE,
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EnumIndexOverflowTest".p(), rt::zeroed!(allocator<i8>))).0), c"GlobalObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 15)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".p(), 15), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".p(), 15), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEnumIndexOverflowTestGlobalObjectTest>(TestFactoryImpl::<EnumIndexOverflowTestGlobalObjectTest>::new_enum_index_overflow_test_global_object_test())).0).release().cast())
    };
}

impl EnumIndexOverflowTestGlobalObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ENUM_INDEX_OVERFLOW_TEST_GLOBAL_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: EnumIndexOverflowTestGlobalObjectTestVtable {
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
