// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/struct-types-unittest.cc

use crate::lib::memory::{
    UniquePtrStructTypesTestCopyingOffsetsTest, UniquePtrStructTypesTestEmptyTest,
    UniquePtrStructTypesTestOneFieldTest, UniquePtrStructTypesTestPackingTest,
    UniquePtrStructTypesTestSharedStructTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{TAGGED_SIZE, UINT32_SIZE};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::struct_types::{ComputeOffsets, StructType, StructTypeBase, StructTypeBaseBuilderImplStructTypeZone};
use crate::src::wasm::value_type::{WASM_F64, WASM_I16, WASM_I32, WASM_I64, WASM_I8};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_struct_types_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl StructTypesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const STRUCT_TYPES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTestVtable {
    pub destroy: unsafe fn(*mut StructTypesTest),
    pub delete: unsafe fn(*mut StructTypesTest),
    pub set_up: unsafe fn(*mut StructTypesTest),
    pub tear_down: unsafe fn(*mut StructTypesTest),
    pub test_body: unsafe fn(*mut StructTypesTest),
    pub setup: unsafe fn(*mut StructTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRUCT_TYPES_TEST_VTABLE: rt::Const<(rt::VTable<StructTypesTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StructTypesTestVtable {
        destroy: StructTypesTest::destroy,
        delete: |p0| unsafe {
            StructTypesTest::destroy(p0);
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
pub struct StructTypesTestEmptyTest {
    pub base: StructTypesTest,
}

impl StructTypesTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        let type_ = StructTypeBaseBuilderImplStructTypeZone::build(&raw mut builder, ComputeOffsets::ComputeOffsets);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"type->total_fields_size()".as_ptr(),
                &0,
                &StructTypeBase::total_fields_size(type_ as *const StructTypeBase),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        18,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(true),
        );
        let shared_type =
            StructTypeBaseBuilderImplStructTypeZone::build(&raw mut builder, ComputeOffsets::ComputeOffsets);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"shared_type->total_fields_size()".as_ptr(),
                &0,
                &StructTypeBase::total_fields_size(shared_type as *const StructTypeBase),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut desc_builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            true,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        let desc_type =
            StructTypeBaseBuilderImplStructTypeZone::build(&raw mut desc_builder, ComputeOffsets::ComputeOffsets);
        if (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"desc_type->total_fields_size()".as_ptr(),
                    &0,
                    &StructTypeBase::total_fields_size(desc_type as *const StructTypeBase),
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
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            29,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"uint32_t{kTaggedSize}".as_ptr(),
                    c"desc_type->total_fields_size()".as_ptr(),
                    &(TAGGED_SIZE as u32),
                    &StructTypeBase::total_fields_size(desc_type as *const StructTypeBase),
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
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            31,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrStructTypesTestEmptyTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"StructTypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Empty".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_struct_types_test(),
                SuiteApiResolver::<StructTypesTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                    15,
                ),
                SuiteApiResolver::<StructTypesTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                    15,
                ),
                UniquePtrStructTypesTestEmptyTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<StructTypesTestEmptyTest>>(
                        TestFactoryImplVtable::<StructTypesTestEmptyTest>::new_struct_types_test_empty_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl StructTypesTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StructTypesTest::construct(this as *mut StructTypesTest);
        *(this as *mut *const rt::Table) = &raw const STRUCT_TYPES_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StructTypesTest::destroy(this as *mut StructTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut StructTypesTestEmptyTest),
    pub delete: unsafe fn(*mut StructTypesTestEmptyTest),
    pub set_up: unsafe fn(*mut StructTypesTestEmptyTest),
    pub tear_down: unsafe fn(*mut StructTypesTestEmptyTest),
    pub test_body: unsafe fn(*mut StructTypesTestEmptyTest),
    pub setup: unsafe fn(*mut StructTypesTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRUCT_TYPES_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<StructTypesTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StructTypesTestEmptyTestVtable {
            destroy: StructTypesTestEmptyTest::destroy,
            delete: |p0| unsafe {
                StructTypesTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StructTypesTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTestOneFieldTest {
    pub base: StructTypesTest,
}

impl StructTypesTestOneFieldTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I32.to_value_type(), true, 0);
        let type_ = StructTypeBaseBuilderImplStructTypeZone::build(&raw mut builder, ComputeOffsets::ComputeOffsets);
        let expected = UINT32_SIZE.max(TAGGED_SIZE) as u32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"type->total_fields_size()".as_ptr(),
                &raw const expected,
                &StructTypeBase::total_fields_size(type_ as *const StructTypeBase),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"type->field_offset(0)".as_ptr(),
                &0,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 0),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut desc_builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            true,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut desc_builder, WASM_I32.to_value_type(), true, 0);
        let desc_type =
            StructTypeBaseBuilderImplStructTypeZone::build(&raw mut desc_builder, ComputeOffsets::ComputeOffsets);
        if (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"desc_type->total_fields_size()".as_ptr(),
                    &raw const expected,
                    &StructTypeBase::total_fields_size(desc_type as *const StructTypeBase),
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
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            48,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"desc_type->field_offset(0)".as_ptr(),
                    &0,
                    &StructTypeBase::field_offset(desc_type as *const StructTypeBase, 0),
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
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            49,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"uint32_t{kTaggedSize + std::max(kUInt32Size, kTaggedSize)}".as_ptr(),
                    c"desc_type->total_fields_size()".as_ptr(),
                    &(TAGGED_SIZE.wrapping_add(UINT32_SIZE.max(TAGGED_SIZE)) as u32),
                    &StructTypeBase::total_fields_size(desc_type as *const StructTypeBase),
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
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"uint32_t{kTaggedSize}".as_ptr(),
                    c"desc_type->field_offset(0)".as_ptr(),
                    &(TAGGED_SIZE as u32),
                    &StructTypeBase::field_offset(desc_type as *const StructTypeBase, 0),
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
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            53,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static STRUCT_TYPES_TEST_ONE_FIELD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_struct_types_test_one_field_test_test_info() {
    *STRUCT_TYPES_TEST_ONE_FIELD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStructTypesTestOneFieldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StructTypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_struct_types_test(),
            SuiteApiResolver::<StructTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<StructTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrStructTypesTestOneFieldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StructTypesTestOneFieldTest>>(
                    TestFactoryImplVtable::<StructTypesTestOneFieldTest>::new_struct_types_test_one_field_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StructTypesTestOneFieldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StructTypesTest::construct(this as *mut StructTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const STRUCT_TYPES_TEST_ONE_FIELD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StructTypesTest::destroy(this as *mut StructTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTestOneFieldTestVtable {
    pub destroy: unsafe fn(*mut StructTypesTestOneFieldTest),
    pub delete: unsafe fn(*mut StructTypesTestOneFieldTest),
    pub set_up: unsafe fn(*mut StructTypesTestOneFieldTest),
    pub tear_down: unsafe fn(*mut StructTypesTestOneFieldTest),
    pub test_body: unsafe fn(*mut StructTypesTestOneFieldTest),
    pub setup: unsafe fn(*mut StructTypesTestOneFieldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRUCT_TYPES_TEST_ONE_FIELD_TEST_VTABLE: rt::Const<(rt::VTable<StructTypesTestOneFieldTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StructTypesTestOneFieldTestVtable {
            destroy: StructTypesTestOneFieldTest::destroy,
            delete: |p0| unsafe {
                StructTypesTestOneFieldTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StructTypesTestOneFieldTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTestPackingTest {
    pub base: StructTypesTest,
}

impl StructTypesTestPackingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            5,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I64.to_value_type(), true, 0);
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I8.to_value_type(), true, 0);
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I32.to_value_type(), true, 0);
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I16.to_value_type(), true, 0);
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I8.to_value_type(), true, 0);
        let type_ = StructTypeBaseBuilderImplStructTypeZone::build(&raw mut builder, ComputeOffsets::ComputeOffsets);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"type->total_fields_size()".as_ptr(),
                &16,
                &StructTypeBase::total_fields_size(type_ as *const StructTypeBase),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"type->field_offset(0)".as_ptr(),
                &0,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 0),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"8u".as_ptr(),
                c"type->field_offset(1)".as_ptr(),
                &8,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 1),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"12u".as_ptr(),
                c"type->field_offset(2)".as_ptr(),
                &12,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 2),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"10u".as_ptr(),
                c"type->field_offset(3)".as_ptr(),
                &10,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 3),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"9u".as_ptr(),
                c"type->field_offset(4)".as_ptr(),
                &9,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 4),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STRUCT_TYPES_TEST_PACKING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_struct_types_test_packing_test_test_info() {
    *STRUCT_TYPES_TEST_PACKING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStructTypesTestPackingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StructTypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Packing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_struct_types_test(),
            SuiteApiResolver::<StructTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<StructTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                57,
            ),
            UniquePtrStructTypesTestPackingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StructTypesTestPackingTest>>(
                    TestFactoryImplVtable::<StructTypesTestPackingTest>::new_struct_types_test_packing_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StructTypesTestPackingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StructTypesTest::construct(this as *mut StructTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const STRUCT_TYPES_TEST_PACKING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StructTypesTest::destroy(this as *mut StructTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTestPackingTestVtable {
    pub destroy: unsafe fn(*mut StructTypesTestPackingTest),
    pub delete: unsafe fn(*mut StructTypesTestPackingTest),
    pub set_up: unsafe fn(*mut StructTypesTestPackingTest),
    pub tear_down: unsafe fn(*mut StructTypesTestPackingTest),
    pub test_body: unsafe fn(*mut StructTypesTestPackingTest),
    pub setup: unsafe fn(*mut StructTypesTestPackingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRUCT_TYPES_TEST_PACKING_TEST_VTABLE: rt::Const<(rt::VTable<StructTypesTestPackingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StructTypesTestPackingTestVtable {
            destroy: StructTypesTestPackingTest::destroy,
            delete: |p0| unsafe {
                StructTypesTestPackingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StructTypesTestPackingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTestCopyingOffsetsTest {
    pub base: StructTypesTest,
}

impl StructTypesTestCopyingOffsetsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            5,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I64.to_value_type(), true, 0);
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I8.to_value_type(), true, 0);
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I32.to_value_type(), true, 0);
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I16.to_value_type(), true, 0);
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I8.to_value_type(), true, 0);
        let type_ = StructTypeBaseBuilderImplStructTypeZone::build(&raw mut builder, ComputeOffsets::ComputeOffsets);
        let mut copy_builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            StructTypeBase::field_count(type_ as *const StructTypeBase),
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            StructTypeBaseBuilderImplStructTypeZone::add_field(
                &raw mut copy_builder,
                StructType::field(type_, i),
                StructTypeBase::mutability(type_ as *const StructTypeBase, i),
                StructTypeBase::field_offset(type_ as *const StructTypeBase, i),
            );
            i += 1;
        }
        StructTypeBaseBuilderImplStructTypeZone::set_total_fields_size(
            &raw mut copy_builder,
            StructTypeBase::total_fields_size(type_ as *const StructTypeBase),
        );
        let copy =
            StructTypeBaseBuilderImplStructTypeZone::build(&raw mut copy_builder, ComputeOffsets::ComputeOffsets);
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"type->field_offset(i)".as_ptr(),
                    c"copy->field_offset(i)".as_ptr(),
                    &StructTypeBase::field_offset(type_ as *const StructTypeBase, i),
                    &StructTypeBase::field_offset(copy as *const StructTypeBase, i),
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
                            c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                            92,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"type->total_fields_size()".as_ptr(),
                c"copy->total_fields_size()".as_ptr(),
                &StructTypeBase::total_fields_size(type_ as *const StructTypeBase),
                &StructTypeBase::total_fields_size(copy as *const StructTypeBase),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STRUCT_TYPES_TEST_COPYING_OFFSETS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_struct_types_test_copying_offsets_test_test_info() {
    *STRUCT_TYPES_TEST_COPYING_OFFSETS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStructTypesTestCopyingOffsetsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StructTypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CopyingOffsets".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_struct_types_test(),
            SuiteApiResolver::<StructTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<StructTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                73,
            ),
            UniquePtrStructTypesTestCopyingOffsetsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StructTypesTestCopyingOffsetsTest>>(TestFactoryImplVtable::<StructTypesTestCopyingOffsetsTest>::new_struct_types_test_copying_offsets_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StructTypesTestCopyingOffsetsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StructTypesTest::construct(this as *mut StructTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const STRUCT_TYPES_TEST_COPYING_OFFSETS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StructTypesTest::destroy(this as *mut StructTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTestCopyingOffsetsTestVtable {
    pub destroy: unsafe fn(*mut StructTypesTestCopyingOffsetsTest),
    pub delete: unsafe fn(*mut StructTypesTestCopyingOffsetsTest),
    pub set_up: unsafe fn(*mut StructTypesTestCopyingOffsetsTest),
    pub tear_down: unsafe fn(*mut StructTypesTestCopyingOffsetsTest),
    pub test_body: unsafe fn(*mut StructTypesTestCopyingOffsetsTest),
    pub setup: unsafe fn(*mut StructTypesTestCopyingOffsetsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRUCT_TYPES_TEST_COPYING_OFFSETS_TEST_VTABLE: rt::Const<(
    rt::VTable<StructTypesTestCopyingOffsetsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StructTypesTestCopyingOffsetsTestVtable {
        destroy: StructTypesTestCopyingOffsetsTest::destroy,
        delete: |p0| unsafe {
            StructTypesTestCopyingOffsetsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StructTypesTestCopyingOffsetsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTestSharedStructTest {
    pub base: StructTypesTest,
}

impl StructTypesTestSharedStructTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            4,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(true),
        );
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I8.to_value_type(), true, 0);
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I64.to_value_type(), true, 0);
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_I16.to_value_type(), true, 0);
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut builder, WASM_F64.to_value_type(), true, 0);
        let type_ = StructTypeBaseBuilderImplStructTypeZone::build(&raw mut builder, ComputeOffsets::ComputeOffsets);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"24u".as_ptr(),
                c"type->total_fields_size()".as_ptr(),
                &24,
                &StructTypeBase::total_fields_size(type_ as *const StructTypeBase),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"type->field_offset(0)".as_ptr(),
                &0,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 0),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // i64 is 8-Byte-aligned in shared structs.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"8u".as_ptr(),
                c"type->field_offset(1)".as_ptr(),
                &8,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 1),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The i16 uses the gap caused by the i64 alignment.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"type->field_offset(2)".as_ptr(),
                &2,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 2),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // f64 also uses 8-Byte-alignment.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"type->field_offset(3)".as_ptr(),
                &16,
                &StructTypeBase::field_offset(type_ as *const StructTypeBase, 3),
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
                        c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STRUCT_TYPES_TEST_SHARED_STRUCT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_struct_types_test_shared_struct_test_test_info() {
    *STRUCT_TYPES_TEST_SHARED_STRUCT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStructTypesTestSharedStructTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StructTypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SharedStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_struct_types_test(),
            SuiteApiResolver::<StructTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<StructTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrStructTypesTestSharedStructTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StructTypesTestSharedStructTest>>(
                    TestFactoryImplVtable::<StructTypesTestSharedStructTest>::new_struct_types_test_shared_struct_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StructTypesTestSharedStructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StructTypesTest::construct(this as *mut StructTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const STRUCT_TYPES_TEST_SHARED_STRUCT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StructTypesTest::destroy(this as *mut StructTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTestSharedStructTestVtable {
    pub destroy: unsafe fn(*mut StructTypesTestSharedStructTest),
    pub delete: unsafe fn(*mut StructTypesTestSharedStructTest),
    pub set_up: unsafe fn(*mut StructTypesTestSharedStructTest),
    pub tear_down: unsafe fn(*mut StructTypesTestSharedStructTest),
    pub test_body: unsafe fn(*mut StructTypesTestSharedStructTest),
    pub setup: unsafe fn(*mut StructTypesTestSharedStructTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRUCT_TYPES_TEST_SHARED_STRUCT_TEST_VTABLE: rt::Const<
    (rt::VTable<StructTypesTestSharedStructTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StructTypesTestSharedStructTestVtable {
        destroy: StructTypesTestSharedStructTest::destroy,
        delete: |p0| unsafe {
            StructTypesTestSharedStructTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StructTypesTestSharedStructTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
