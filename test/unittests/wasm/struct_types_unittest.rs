// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/struct-types-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrStructTypesTestCopyingOffsetsTest, UniquePtrStructTypesTestEmptyTest,
    UniquePtrStructTypesTestOneFieldTest, UniquePtrStructTypesTestPackingTest,
    UniquePtrStructTypesTestSharedStructTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::globals::{TAGGED_SIZE, UINT32_SIZE};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::struct_types::{BuilderImpl, ComputeOffsets, StructType};
use crate::src::wasm::value_type::{ValueType, WASM_F64, WASM_I16, WASM_I32, WASM_I64, WASM_I8};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_struct_types_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypesTest {
    pub base: TestWithZone,
}

rt::derives!(StructTypesTest, base: TestWithZone);

impl StructTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRUCT_TYPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: StructTypesTestVtable {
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
pub struct StructTypesTestEmptyTest {
    pub base: StructTypesTest,
}

rt::derives!(StructTypesTestEmptyTest, base: StructTypesTest);

impl StructTypesTestEmptyTest {
    pub unsafe fn test_body(&self) {
        let builder = BuilderImpl::<StructType, ValueType, Zone>::new(self.zone(), 0, false, SharedFlag::new(false));
        let type_ = builder.build(ComputeOffsets::ComputeOffsets);
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut type_.total_fields_size()),
            c"0u",
            c"type->total_fields_size()",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            18
        );
        BuilderImpl::<StructType, ValueType, Zone>::new(self.zone(), 0, false, SharedFlag::new(true));
        let shared_type = builder.build(ComputeOffsets::ComputeOffsets);
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut shared_type.total_fields_size()),
            c"0u",
            c"shared_type->total_fields_size()",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            23
        );
        let desc_builder =
            BuilderImpl::<StructType, ValueType, Zone>::new(self.zone(), 0, true, SharedFlag::new(false));
        let desc_type = desc_builder.build(ComputeOffsets::ComputeOffsets);
        if V8_FLAGS.wasm_merged_descriptors.to_value() {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"0u".p(), c"desc_type->total_fields_size()".p(), Ptr::to(&mut 0), Ptr::to(&mut desc_type.total_fields_size())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                        29,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        } else {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"uint32_t{kTaggedSize}".p(), c"desc_type->total_fields_size()".p(), Ptr::to(&mut (TAGGED_SIZE as u32)), Ptr::to(&mut desc_type.total_fields_size())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                        31,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StructTypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    15,
                ))
                .0,
            ),
            get_type_id_struct_types_test(),
            SuiteApiResolver::<StructTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                15,
            ),
            SuiteApiResolver::<StructTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                15,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStructTypesTestEmptyTest>(TestFactoryImpl::<
                    StructTypesTestEmptyTest,
                >::new_struct_types_test_empty_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StructTypesTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StructTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRUCT_TYPES_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StructTypesTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: StructTypesTestEmptyTestVtable {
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
pub struct StructTypesTestOneFieldTest {
    pub base: StructTypesTest,
}

rt::derives!(StructTypesTestOneFieldTest, base: StructTypesTest);

impl StructTypesTestOneFieldTest {
    pub unsafe fn test_body(&self) {
        let builder = BuilderImpl::<StructType, ValueType, Zone>::new(self.zone(), 1, false, SharedFlag::new(false));
        builder.add_field(WASM_I32.to_value_type(), true, 0);
        let type_ = builder.build(ComputeOffsets::ComputeOffsets);
        let expected = UINT32_SIZE.max(TAGGED_SIZE) as u32;
        expect_eq_3!(
            expected.p(),
            Ptr::to(&mut type_.total_fields_size()),
            c"expected",
            c"type->total_fields_size()",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            40
        );
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut type_.field_offset(0)),
            c"0u",
            c"type->field_offset(0)",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            41
        );
        let desc_builder =
            BuilderImpl::<StructType, ValueType, Zone>::new(self.zone(), 1, true, SharedFlag::new(false));
        desc_builder.add_field(WASM_I32.to_value_type(), true, 0);
        let desc_type = desc_builder.build(ComputeOffsets::ComputeOffsets);
        if V8_FLAGS.wasm_merged_descriptors.to_value() {
            expect_eq_3!(
                expected.p(),
                Ptr::to(&mut desc_type.total_fields_size()),
                c"expected",
                c"desc_type->total_fields_size()",
                c"../../test/unittests/wasm/struct-types-unittest.cc",
                48
            );
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"0u".p(), c"desc_type->field_offset(0)".p(), Ptr::to(&mut 0), Ptr::to(&mut desc_type.field_offset(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                        49,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        } else {
            expect_eq_3!(
                Ptr::to(&mut (TAGGED_SIZE.wrapping_add(UINT32_SIZE.max(TAGGED_SIZE)) as u32)),
                Ptr::to(&mut desc_type.total_fields_size()),
                c"uint32_t{kTaggedSize + std::max(kUInt32Size, kTaggedSize)}",
                c"desc_type->total_fields_size()",
                c"../../test/unittests/wasm/struct-types-unittest.cc",
                52
            );
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"uint32_t{kTaggedSize}".p(), c"desc_type->field_offset(0)".p(), Ptr::to(&mut (TAGGED_SIZE as u32)), Ptr::to(&mut desc_type.field_offset(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                        53,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static STRUCT_TYPES_TEST_ONE_FIELD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_struct_types_test_one_field_test_test_info() {
    *STRUCT_TYPES_TEST_ONE_FIELD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StructTypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"OneField".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    35,
                ))
                .0,
            ),
            get_type_id_struct_types_test(),
            SuiteApiResolver::<StructTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                35,
            ),
            SuiteApiResolver::<StructTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                35,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStructTypesTestOneFieldTest>(
                    TestFactoryImpl::<StructTypesTestOneFieldTest>::new_struct_types_test_one_field_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StructTypesTestOneFieldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StructTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRUCT_TYPES_TEST_ONE_FIELD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StructTypesTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: StructTypesTestOneFieldTestVtable {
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
pub struct StructTypesTestPackingTest {
    pub base: StructTypesTest,
}

rt::derives!(StructTypesTestPackingTest, base: StructTypesTest);

impl StructTypesTestPackingTest {
    pub unsafe fn test_body(&self) {
        let builder = BuilderImpl::<StructType, ValueType, Zone>::new(self.zone(), 5, false, SharedFlag::new(false));
        builder.add_field(WASM_I64.to_value_type(), true, 0);
        builder.add_field(WASM_I8.to_value_type(), true, 0);
        builder.add_field(WASM_I32.to_value_type(), true, 0);
        builder.add_field(WASM_I16.to_value_type(), true, 0);
        builder.add_field(WASM_I8.to_value_type(), true, 0);
        let type_ = builder.build(ComputeOffsets::ComputeOffsets);
        expect_eq_3!(
            Ptr::to(&mut 16),
            Ptr::to(&mut type_.total_fields_size()),
            c"16u",
            c"type->total_fields_size()",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            65
        );
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut type_.field_offset(0)),
            c"0u",
            c"type->field_offset(0)",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            66
        );
        expect_eq_3!(
            Ptr::to(&mut 8),
            Ptr::to(&mut type_.field_offset(1)),
            c"8u",
            c"type->field_offset(1)",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            67
        );
        expect_eq_3!(
            Ptr::to(&mut 12),
            Ptr::to(&mut type_.field_offset(2)),
            c"12u",
            c"type->field_offset(2)",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            68
        );
        expect_eq_3!(
            Ptr::to(&mut 10),
            Ptr::to(&mut type_.field_offset(3)),
            c"10u",
            c"type->field_offset(3)",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            69
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"9u".p(), c"type->field_offset(4)".p(), Ptr::to(&mut 9), Ptr::to(&mut type_.field_offset(4))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                    70,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static STRUCT_TYPES_TEST_PACKING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_struct_types_test_packing_test_test_info() {
    *STRUCT_TYPES_TEST_PACKING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StructTypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Packing".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    57,
                ))
                .0,
            ),
            get_type_id_struct_types_test(),
            SuiteApiResolver::<StructTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                57,
            ),
            SuiteApiResolver::<StructTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                57,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStructTypesTestPackingTest>(
                    TestFactoryImpl::<StructTypesTestPackingTest>::new_struct_types_test_packing_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StructTypesTestPackingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StructTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRUCT_TYPES_TEST_PACKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StructTypesTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: StructTypesTestPackingTestVtable {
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
pub struct StructTypesTestCopyingOffsetsTest {
    pub base: StructTypesTest,
}

rt::derives!(StructTypesTestCopyingOffsetsTest, base: StructTypesTest);

impl StructTypesTestCopyingOffsetsTest {
    pub unsafe fn test_body(&self) {
        let builder = BuilderImpl::<StructType, ValueType, Zone>::new(self.zone(), 5, false, SharedFlag::new(false));
        builder.add_field(WASM_I64.to_value_type(), true, 0);
        builder.add_field(WASM_I8.to_value_type(), true, 0);
        builder.add_field(WASM_I32.to_value_type(), true, 0);
        builder.add_field(WASM_I16.to_value_type(), true, 0);
        builder.add_field(WASM_I8.to_value_type(), true, 0);
        let type_ = builder.build(ComputeOffsets::ComputeOffsets);
        let copy_builder = BuilderImpl::<StructType, ValueType, Zone>::new(
            self.zone(),
            type_.field_count(),
            false,
            SharedFlag::new(false),
        );
        let mut i: u32 = 0;
        while i < type_.field_count() {
            copy_builder.add_field(type_.field(i), type_.mutability(i), type_.field_offset(i));
            i += 1;
        }
        copy_builder.set_total_fields_size(type_.total_fields_size());
        let copy = copy_builder.build(ComputeOffsets::ComputeOffsets);
        let mut i: u32 = 0;
        while i < type_.field_count() {
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"type->field_offset(i)".p(), c"copy->field_offset(i)".p(), Ptr::to(&mut type_.field_offset(i)), Ptr::to(&mut copy.field_offset(i))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                            92,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i += 1;
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"type->total_fields_size()".p(), c"copy->total_fields_size()".p(), Ptr::to(&mut type_.total_fields_size()), Ptr::to(&mut copy.total_fields_size())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                    94,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static STRUCT_TYPES_TEST_COPYING_OFFSETS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_struct_types_test_copying_offsets_test_test_info() {
    *STRUCT_TYPES_TEST_COPYING_OFFSETS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StructTypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CopyingOffsets".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    73,
                ))
                .0,
            ),
            get_type_id_struct_types_test(),
            SuiteApiResolver::<StructTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                73,
            ),
            SuiteApiResolver::<StructTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                73,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStructTypesTestCopyingOffsetsTest>(
                    TestFactoryImpl::<StructTypesTestCopyingOffsetsTest>::new_struct_types_test_copying_offsets_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StructTypesTestCopyingOffsetsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StructTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRUCT_TYPES_TEST_COPYING_OFFSETS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StructTypesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: StructTypesTestCopyingOffsetsTestVtable {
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
pub struct StructTypesTestSharedStructTest {
    pub base: StructTypesTest,
}

rt::derives!(StructTypesTestSharedStructTest, base: StructTypesTest);

impl StructTypesTestSharedStructTest {
    pub unsafe fn test_body(&self) {
        let builder = BuilderImpl::<StructType, ValueType, Zone>::new(self.zone(), 4, false, SharedFlag::new(true));
        builder.add_field(WASM_I8.to_value_type(), true, 0);
        builder.add_field(WASM_I64.to_value_type(), true, 0);
        builder.add_field(WASM_I16.to_value_type(), true, 0);
        builder.add_field(WASM_F64.to_value_type(), true, 0);
        let type_ = builder.build(ComputeOffsets::ComputeOffsets);
        expect_eq_3!(
            Ptr::to(&mut 24),
            Ptr::to(&mut type_.total_fields_size()),
            c"24u",
            c"type->total_fields_size()",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            104
        );
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut type_.field_offset(0)),
            c"0u",
            c"type->field_offset(0)",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            105
        );
        // i64 is 8-Byte-aligned in shared structs.
        expect_eq_3!(
            Ptr::to(&mut 8),
            Ptr::to(&mut type_.field_offset(1)),
            c"8u",
            c"type->field_offset(1)",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            107
        );
        // The i16 uses the gap caused by the i64 alignment.
        expect_eq_3!(
            Ptr::to(&mut 2),
            Ptr::to(&mut type_.field_offset(2)),
            c"2u",
            c"type->field_offset(2)",
            c"../../test/unittests/wasm/struct-types-unittest.cc",
            109
        );
        // f64 also uses 8-Byte-alignment.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"16u".p(), c"type->field_offset(3)".p(), Ptr::to(&mut 16), Ptr::to(&mut type_.field_offset(3))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                    111,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static STRUCT_TYPES_TEST_SHARED_STRUCT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_struct_types_test_shared_struct_test_test_info() {
    *STRUCT_TYPES_TEST_SHARED_STRUCT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StructTypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SharedStruct".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    97,
                ))
                .0,
            ),
            get_type_id_struct_types_test(),
            SuiteApiResolver::<StructTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                97,
            ),
            SuiteApiResolver::<StructTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/struct-types-unittest.cc".p(),
                97,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStructTypesTestSharedStructTest>(
                    TestFactoryImpl::<StructTypesTestSharedStructTest>::new_struct_types_test_shared_struct_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StructTypesTestSharedStructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StructTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRUCT_TYPES_TEST_SHARED_STRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StructTypesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: StructTypesTestSharedStructTestVtable {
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
