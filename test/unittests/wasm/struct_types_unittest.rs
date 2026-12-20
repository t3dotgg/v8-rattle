// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/struct-types-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_98a1_798a1, make_unique_T_712, unique_ptr_0432, unique_ptr_1322, unique_ptr_169d, unique_ptr_8c44,
};
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{kTaggedSize, kUInt32Size};
use crate::src::flags::flags::v8_flags;
use crate::src::wasm::struct_types::{
    StructType, StructTypeBase, StructTypeBase_BuilderImpl_StructType_ValueType_Zone, kComputeOffsets,
};
use crate::src::wasm::value_type::{kWasmF64, kWasmI16, kWasmI32, kWasmI64, kWasmI8};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_StructTypesTest;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest_vtable {
    pub destroy: unsafe fn(*mut StructTypesTest),
    pub delete: unsafe fn(*mut StructTypesTest),
    pub SetUp: unsafe fn(*mut StructTypesTest),
    pub TearDown: unsafe fn(*mut StructTypesTest),
    pub TestBody: unsafe fn(*mut StructTypesTest),
    pub Setup: unsafe fn(*mut StructTypesTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StructTypesTest_VTABLE: rt::Const<(rt::VTable<StructTypesTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StructTypesTest_vtable {
        destroy: StructTypesTest::dtor,
        delete: |p0| unsafe {
            StructTypesTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StructTypesTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const StructTypesTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest_Empty_Test {
    pub base: StructTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut StructTypesTest_Empty_Test),
    pub delete: unsafe fn(*mut StructTypesTest_Empty_Test),
    pub SetUp: unsafe fn(*mut StructTypesTest_Empty_Test),
    pub TearDown: unsafe fn(*mut StructTypesTest_Empty_Test),
    pub TestBody: unsafe fn(*mut StructTypesTest_Empty_Test),
    pub Setup: unsafe fn(*mut StructTypesTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StructTypesTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<StructTypesTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StructTypesTest_Empty_Test_vtable {
            destroy: StructTypesTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                StructTypesTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StructTypesTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StructTypesTest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StructTypesTest::ctor(this as *mut StructTypesTest);
        *(this as *mut *const rt::Table) = &raw const StructTypesTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        let type_ = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
            &raw mut builder,
            kComputeOffsets,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"type->total_fields_size()".as_ptr(),
                &0,
                &StructTypeBase::total_fields_size(type_ as *const StructTypeBase),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        18,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
        );
        let shared_type = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
            &raw mut builder,
            kComputeOffsets,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"shared_type->total_fields_size()".as_ptr(),
                &0,
                &StructTypeBase::total_fields_size(shared_type as *const StructTypeBase),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut desc_builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            true,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        let desc_type = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
            &raw mut desc_builder,
            kComputeOffsets,
        );
        if (*v8_flags.p()).wasm_merged_descriptors.to_bool() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"desc_type->total_fields_size()".as_ptr(),
                    &0,
                    &StructTypeBase::total_fields_size(desc_type as *const StructTypeBase),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            29,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"uint32_t{kTaggedSize}".as_ptr(),
                    c"desc_type->total_fields_size()".as_ptr(),
                    &(kTaggedSize as u32),
                    &StructTypeBase::total_fields_size(desc_type as *const StructTypeBase),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            31,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
    }
}

pub static StructTypesTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StructTypesTest_Empty_Test_test_info_() {
    *StructTypesTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1322);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StructTypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    15,
                );
                t_2.live()
            },
            GetTypeId_StructTypesTest(),
            SuiteApiResolver::<StructTypesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver::<StructTypesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                15,
            ),
            unique_ptr_1322::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StructTypesTest_Empty_Test>>(TestFactoryImpl::<
                    StructTypesTest_Empty_Test,
                >::internal_new_4b536(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StructTypesTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StructTypesTest::dtor(this as *mut StructTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest_OneField_Test {
    pub base: StructTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest_OneField_Test_vtable {
    pub destroy: unsafe fn(*mut StructTypesTest_OneField_Test),
    pub delete: unsafe fn(*mut StructTypesTest_OneField_Test),
    pub SetUp: unsafe fn(*mut StructTypesTest_OneField_Test),
    pub TearDown: unsafe fn(*mut StructTypesTest_OneField_Test),
    pub TestBody: unsafe fn(*mut StructTypesTest_OneField_Test),
    pub Setup: unsafe fn(*mut StructTypesTest_OneField_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StructTypesTest_OneField_Test_VTABLE: rt::Const<(rt::VTable<StructTypesTest_OneField_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StructTypesTest_OneField_Test_vtable {
            destroy: StructTypesTest_OneField_Test::dtor,
            delete: |p0| unsafe {
                StructTypesTest_OneField_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StructTypesTest_OneField_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StructTypesTest_OneField_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StructTypesTest::ctor(this as *mut StructTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const StructTypesTest_OneField_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI32.to_ValueType(),
            true,
            0,
        );
        let type_ = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
            &raw mut builder,
            kComputeOffsets,
        );
        let expected = kUInt32Size.max(kTaggedSize) as u32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"type->total_fields_size()".as_ptr(),
                &raw const expected,
                &StructTypeBase::total_fields_size(type_ as *const StructTypeBase),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"type->field_offset(0)".as_ptr(),
                &0,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 0),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut desc_builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            true,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut desc_builder,
            kWasmI32.to_ValueType(),
            true,
            0,
        );
        let desc_type = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
            &raw mut desc_builder,
            kComputeOffsets,
        );
        if (*v8_flags.p()).wasm_merged_descriptors.to_bool() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"desc_type->total_fields_size()".as_ptr(),
                    &raw const expected,
                    &StructTypeBase::total_fields_size(desc_type as *const StructTypeBase),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            48,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"desc_type->field_offset(0)".as_ptr(),
                    &0,
                    &StructTypeBase::field_offset(desc_type as *const StructTypeBase, 0),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            49,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"uint32_t{kTaggedSize + std::max(kUInt32Size, kTaggedSize)}".as_ptr(),
                    c"desc_type->total_fields_size()".as_ptr(),
                    &(kTaggedSize.wrapping_add(kUInt32Size.max(kTaggedSize)) as u32),
                    &StructTypeBase::total_fields_size(desc_type as *const StructTypeBase),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"uint32_t{kTaggedSize}".as_ptr(),
                    c"desc_type->field_offset(0)".as_ptr(),
                    &(kTaggedSize as u32),
                    &StructTypeBase::field_offset(desc_type as *const StructTypeBase, 0),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            53,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        }
    }
}

pub static StructTypesTest_OneField_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StructTypesTest_OneField_Test_test_info_() {
    *StructTypesTest_OneField_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_169d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StructTypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_StructTypesTest(),
            SuiteApiResolver::<StructTypesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<StructTypesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_169d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StructTypesTest_OneField_Test>>(TestFactoryImpl::<
                    StructTypesTest_OneField_Test,
                >::internal_new_50a72(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StructTypesTest_OneField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StructTypesTest::dtor(this as *mut StructTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest_Packing_Test {
    pub base: StructTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest_Packing_Test_vtable {
    pub destroy: unsafe fn(*mut StructTypesTest_Packing_Test),
    pub delete: unsafe fn(*mut StructTypesTest_Packing_Test),
    pub SetUp: unsafe fn(*mut StructTypesTest_Packing_Test),
    pub TearDown: unsafe fn(*mut StructTypesTest_Packing_Test),
    pub TestBody: unsafe fn(*mut StructTypesTest_Packing_Test),
    pub Setup: unsafe fn(*mut StructTypesTest_Packing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StructTypesTest_Packing_Test_VTABLE: rt::Const<(rt::VTable<StructTypesTest_Packing_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StructTypesTest_Packing_Test_vtable {
            destroy: StructTypesTest_Packing_Test::dtor,
            delete: |p0| unsafe {
                StructTypesTest_Packing_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StructTypesTest_Packing_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StructTypesTest_Packing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StructTypesTest::ctor(this as *mut StructTypesTest);
        *(this as *mut *const rt::Table) = &raw const StructTypesTest_Packing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            5,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI64.to_ValueType(),
            true,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI8.to_ValueType(),
            true,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI32.to_ValueType(),
            true,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI16.to_ValueType(),
            true,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI8.to_ValueType(),
            true,
            0,
        );
        let type_ = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
            &raw mut builder,
            kComputeOffsets,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"type->total_fields_size()".as_ptr(),
                &16,
                &StructTypeBase::total_fields_size(type_ as *const StructTypeBase),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"type->field_offset(0)".as_ptr(),
                &0,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 0),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"8u".as_ptr(),
                c"type->field_offset(1)".as_ptr(),
                &8,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"12u".as_ptr(),
                c"type->field_offset(2)".as_ptr(),
                &12,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 2),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"10u".as_ptr(),
                c"type->field_offset(3)".as_ptr(),
                &10,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 3),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"9u".as_ptr(),
                c"type->field_offset(4)".as_ptr(),
                &9,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 4),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static StructTypesTest_Packing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StructTypesTest_Packing_Test_test_info_() {
    *StructTypesTest_Packing_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0432);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StructTypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Packing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            GetTypeId_StructTypesTest(),
            SuiteApiResolver::<StructTypesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<StructTypesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_0432::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StructTypesTest_Packing_Test>>(TestFactoryImpl::<
                    StructTypesTest_Packing_Test,
                >::internal_new_ecee9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StructTypesTest_Packing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StructTypesTest::dtor(this as *mut StructTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest_CopyingOffsets_Test {
    pub base: StructTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest_CopyingOffsets_Test_vtable {
    pub destroy: unsafe fn(*mut StructTypesTest_CopyingOffsets_Test),
    pub delete: unsafe fn(*mut StructTypesTest_CopyingOffsets_Test),
    pub SetUp: unsafe fn(*mut StructTypesTest_CopyingOffsets_Test),
    pub TearDown: unsafe fn(*mut StructTypesTest_CopyingOffsets_Test),
    pub TestBody: unsafe fn(*mut StructTypesTest_CopyingOffsets_Test),
    pub Setup: unsafe fn(*mut StructTypesTest_CopyingOffsets_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StructTypesTest_CopyingOffsets_Test_VTABLE: rt::Const<(
    rt::VTable<StructTypesTest_CopyingOffsets_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StructTypesTest_CopyingOffsets_Test_vtable {
        destroy: StructTypesTest_CopyingOffsets_Test::dtor,
        delete: |p0| unsafe {
            StructTypesTest_CopyingOffsets_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StructTypesTest_CopyingOffsets_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StructTypesTest_CopyingOffsets_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StructTypesTest::ctor(this as *mut StructTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const StructTypesTest_CopyingOffsets_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            5,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI64.to_ValueType(),
            true,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI8.to_ValueType(),
            true,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI32.to_ValueType(),
            true,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI16.to_ValueType(),
            true,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI8.to_ValueType(),
            true,
            0,
        );
        let type_ = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
            &raw mut builder,
            kComputeOffsets,
        );
        let mut copy_builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            StructTypeBase::field_count(type_ as *const StructTypeBase),
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
                &raw mut copy_builder,
                StructType::field(type_, i),
                StructTypeBase::mutability(type_ as *const StructTypeBase, i),
                StructTypeBase::field_offset(type_ as *const StructTypeBase, i),
            );
            i = i.wrapping_add(1);
        }
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::set_total_fields_size(
            &raw mut copy_builder,
            StructTypeBase::total_fields_size(type_ as *const StructTypeBase),
        );
        let copy = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
            &raw mut copy_builder,
            kComputeOffsets,
        );
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"type->field_offset(i)".as_ptr(),
                    c"copy->field_offset(i)".as_ptr(),
                    &StructTypeBase::field_offset(type_ as *const StructTypeBase, i),
                    &StructTypeBase::field_offset(copy as *const StructTypeBase, i),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            92,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"type->total_fields_size()".as_ptr(),
                c"copy->total_fields_size()".as_ptr(),
                &StructTypeBase::total_fields_size(type_ as *const StructTypeBase),
                &StructTypeBase::total_fields_size(copy as *const StructTypeBase),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static StructTypesTest_CopyingOffsets_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StructTypesTest_CopyingOffsets_Test_test_info_() {
    *StructTypesTest_CopyingOffsets_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_98a1_798a1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StructTypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CopyingOffsets".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTypeId_StructTypesTest(),
            SuiteApiResolver::<StructTypesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<StructTypesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                73,
            ),
            __Cr_unique_ptr_98a1_798a1::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<StructTypesTest_CopyingOffsets_Test>>(TestFactoryImpl::<
                        StructTypesTest_CopyingOffsets_Test,
                    >::internal_new_20dab(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StructTypesTest_CopyingOffsets_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StructTypesTest::dtor(this as *mut StructTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest_SharedStruct_Test {
    pub base: StructTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest_SharedStruct_Test_vtable {
    pub destroy: unsafe fn(*mut StructTypesTest_SharedStruct_Test),
    pub delete: unsafe fn(*mut StructTypesTest_SharedStruct_Test),
    pub SetUp: unsafe fn(*mut StructTypesTest_SharedStruct_Test),
    pub TearDown: unsafe fn(*mut StructTypesTest_SharedStruct_Test),
    pub TestBody: unsafe fn(*mut StructTypesTest_SharedStruct_Test),
    pub Setup: unsafe fn(*mut StructTypesTest_SharedStruct_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StructTypesTest_SharedStruct_Test_VTABLE: rt::Const<
    (rt::VTable<StructTypesTest_SharedStruct_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StructTypesTest_SharedStruct_Test_vtable {
        destroy: StructTypesTest_SharedStruct_Test::dtor,
        delete: |p0| unsafe {
            StructTypesTest_SharedStruct_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StructTypesTest_SharedStruct_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StructTypesTest_SharedStruct_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StructTypesTest::ctor(this as *mut StructTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const StructTypesTest_SharedStruct_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            4,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI8.to_ValueType(),
            true,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI64.to_ValueType(),
            true,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmI16.to_ValueType(),
            true,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut builder,
            kWasmF64.to_ValueType(),
            true,
            0,
        );
        let type_ = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
            &raw mut builder,
            kComputeOffsets,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"24u".as_ptr(),
                c"type->total_fields_size()".as_ptr(),
                &24,
                &StructTypeBase::total_fields_size(type_ as *const StructTypeBase),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"type->field_offset(0)".as_ptr(),
                &0,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 0),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // i64 is 8-Byte-aligned in shared structs.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"8u".as_ptr(),
                c"type->field_offset(1)".as_ptr(),
                &8,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // The i16 uses the gap caused by the i64 alignment.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"type->field_offset(2)".as_ptr(),
                &2,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 2),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // f64 also uses 8-Byte-alignment.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"type->field_offset(3)".as_ptr(),
                &16,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 3),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static StructTypesTest_SharedStruct_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StructTypesTest_SharedStruct_Test_test_info_() {
    *StructTypesTest_SharedStruct_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8c44);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StructTypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SharedStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_StructTypesTest(),
            SuiteApiResolver::<StructTypesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<StructTypesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_8c44::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StructTypesTest_SharedStruct_Test>>(TestFactoryImpl::<
                    StructTypesTest_SharedStruct_Test,
                >::internal_new_7123e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StructTypesTest_SharedStruct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StructTypesTest::dtor(this as *mut StructTypesTest); }
}
