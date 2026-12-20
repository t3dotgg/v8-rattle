// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-crbug-1056054-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_b9e7};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::bit_field::BitField_u32_8_23;
use crate::src::common::globals::kAcquireLoad;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::dictionary::{BaseNameDictionary, GlobalDictionary, GlobalDictionaryShape};
use crate::src::objects::js_objects::{JSGlobalObject, JSObject};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithNativeContextAndZone;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const EnumIndexOverflowTest_GlobalObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let dictionary = DirectHandle::<GlobalDictionary>::internal_new_T_Isolate_ptr_439a9(
            JSGlobalObject::global_dictionary(
                Isolate::global_object(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                ))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                kAcquireLoad,
            ),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::set_next_enumeration_index(
            dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>,
            BitField_u32_8_23::base_kMax_feedb as i32,
        );
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        let name = DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"eeeee".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ));
        JSObject::AddProperty_DirectHandle_Name(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSGlobalObject>(Isolate::global_object(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
            )),
            name,
            value,
            NONE,
        );
    }
}

pub static EnumIndexOverflowTest_GlobalObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EnumIndexOverflowTest_GlobalObject_Test_test_info_() {
    *EnumIndexOverflowTest_GlobalObject_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b9e7);
            <basic_string<i8>>::ctor_0(t_1.p(), c"EnumIndexOverflowTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GlobalObject".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TestWithNativeContextAndZone(),
                SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".as_ptr(),
                    15,
                ),
                SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/regress/regress-crbug-1056054-unittest.cc".as_ptr(),
                    15,
                ),
                unique_ptr_b9e7::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<EnumIndexOverflowTest_GlobalObject_Test>>(
                        TestFactoryImpl::<EnumIndexOverflowTest_GlobalObject_Test>::internal_new_b3bb2(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl EnumIndexOverflowTest_GlobalObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }
}
