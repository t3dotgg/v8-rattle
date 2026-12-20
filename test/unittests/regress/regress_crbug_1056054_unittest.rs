// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-crbug-1056054-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::bit_field::BitField_u32_8_23;
use crate::src::common::globals::kAcquireLoad;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_GlobalDictionary, DirectHandle_JSObject, DirectHandle_Name, DirectHandle_Object,
};
use crate::src::heap::factory::Factory;
use crate::src::objects::dictionary::BaseNameDictionary_GlobalDictionary_1cb1;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject};
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_eb9f_712_3ee15a5be7baeb9f, unique_ptr_b9e7,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithNativeContextAndZone, SuiteApiResolver_TestWithNativeContextAndZone,
};
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumIndexOverflowTest_GlobalObject_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumIndexOverflowTest_GlobalObject_Test_vtable {
    pub destroy: unsafe fn(*mut EnumIndexOverflowTest_GlobalObject_Test),
    pub delete: unsafe fn(*mut EnumIndexOverflowTest_GlobalObject_Test),
    pub SetUp: unsafe fn(*mut EnumIndexOverflowTest_GlobalObject_Test),
    pub TearDown: unsafe fn(*mut EnumIndexOverflowTest_GlobalObject_Test),
    pub TestBody: unsafe fn(*mut EnumIndexOverflowTest_GlobalObject_Test),
    pub Setup: unsafe fn(*mut EnumIndexOverflowTest_GlobalObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EnumIndexOverflowTest_GlobalObject_Test_VTABLE: rt::Const<(
    rt::VTable<EnumIndexOverflowTest_GlobalObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EnumIndexOverflowTest_GlobalObject_Test_vtable {
        destroy: EnumIndexOverflowTest_GlobalObject_Test::dtor,
        delete: |p0| unsafe {
            EnumIndexOverflowTest_GlobalObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EnumIndexOverflowTest_GlobalObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EnumIndexOverflowTest_GlobalObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const EnumIndexOverflowTest_GlobalObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let dictionary = DirectHandle_GlobalDictionary::new_Tagged_GlobalDictionary(
            JSGlobalObject::global_dictionary(
                Isolate::global_object(TestWithNativeContext::isolate(this as *const TestWithNativeContext))
                    .op_arrow()
                    .op_arrow(),
                kAcquireLoad,
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        BaseNameDictionary_GlobalDictionary_1cb1::set_next_enumeration_index(
            dictionary.op_arrow().op_arrow().op_arrow() as *mut BaseNameDictionary_GlobalDictionary_1cb1,
            BitField_u32_8_23::kMax as i32,
        );
        let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let name = DirectHandle_Name::new_String_(Factory::InternalizeUtf8String(
            TestWithNativeContext::factory(this as *const TestWithNativeContext),
            string_view { __data_: c"eeeee".as_ptr(), __size_: 5 },
        ));
        JSObject::AddProperty_DirectHandle_Name(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            DirectHandle_JSObject::new_JSGlobalObject(Isolate::global_object(TestWithNativeContext::isolate(
                this as *const TestWithNativeContext,
            ))),
            name,
            value,
            NONE,
        );
    }
}

pub static EnumIndexOverflowTest_GlobalObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EnumIndexOverflowTest_GlobalObject_Test_test_info_() {
    *EnumIndexOverflowTest_GlobalObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b9e7);
        string::ctor_0(t_1.p(), c"EnumIndexOverflowTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GlobalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    15,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".as_ptr(),
                15,
            ),
            unique_ptr_b9e7::release({
                *t_4.p() = __Cr_make_unique_eb9f_712_3ee15a5be7baeb9f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EnumIndexOverflowTest_GlobalObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}
