// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/constant-array-builder-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::base::logging::{
    CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, CmpGEImpl_usize_usize, CmpLEImpl_usize_usize, V8_Fatal,
};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::copies::base::logging::{CmpEQImpl_u32_u32, CmpEQImpl_usize_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Object, DirectHandle_TrustedFixedArray, Handle_Object, handle_Smi};
use crate::src::handles::maybe_handles::MaybeDirectHandle_Object;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::interpreter::bytecode_operands::operand_size;
use crate::src::interpreter::constant_array_builder::ConstantArrayBuilder;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::Cast_Smi_Object_Tagged;
use crate::src::objects::fixed_array::TaggedArrayBase_bb52;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::shared::copies::src::objects::casting::Cast_HeapNumber_Object_Handle;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_1ef4_712_a1ef4, __Cr_make_unique_4f27_712_24f27, __Cr_make_unique_659a_712_6659a,
    __Cr_make_unique_c7ac_712_0c7ac, __Cr_unique_ptr_318b_1318b, make_unique_0031, make_unique_0dde, make_unique_30ff,
    make_unique_3d45, make_unique_814d, make_unique_92cd, make_unique_d9cb, unique_ptr_0bbb, unique_ptr_30f9,
    unique_ptr_3ee2, unique_ptr_7843, unique_ptr_ac45, unique_ptr_bec5, unique_ptr_c2e5, unique_ptr_f01c,
    unique_ptr_f478, unique_ptr_fa7e,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_OperandSize_OperandSize, CmpNEImpl_4825};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_ConstantArrayBuilderTest, SuiteApiResolver_ConstantArrayBuilderTest,
};
use crate::test_::unittests::test_utils::{TestWithIsolateAndZone, internal_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_vtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest),
    pub SetUp: unsafe fn(*mut ConstantArrayBuilderTest),
    pub TearDown: unsafe fn(*mut ConstantArrayBuilderTest),
    pub TestBody: unsafe fn(*mut ConstantArrayBuilderTest),
    pub Setup: unsafe fn(*mut ConstantArrayBuilderTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantArrayBuilderTest_VTABLE: rt::Const<(rt::VTable<ConstantArrayBuilderTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConstantArrayBuilderTest_vtable {
            destroy: ConstantArrayBuilderTest::dtor,
            delete: |p0| unsafe {
                ConstantArrayBuilderTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ConstantArrayBuilderTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const ConstantArrayBuilderTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }

    pub const k8BitCapacity: usize = ConstantArrayBuilder::k8BitCapacity;

    pub const k16BitCapacity: usize = ConstantArrayBuilder::k16BitCapacity;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_AllocateAllEntries_Test {
    pub base: ConstantArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_AllocateAllEntries_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest_AllocateAllEntries_Test),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest_AllocateAllEntries_Test),
    pub SetUp: unsafe fn(*mut ConstantArrayBuilderTest_AllocateAllEntries_Test),
    pub TearDown: unsafe fn(*mut ConstantArrayBuilderTest_AllocateAllEntries_Test),
    pub TestBody: unsafe fn(*mut ConstantArrayBuilderTest_AllocateAllEntries_Test),
    pub Setup:
        unsafe fn(*mut ConstantArrayBuilderTest_AllocateAllEntries_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantArrayBuilderTest_AllocateAllEntries_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTest_AllocateAllEntries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTest_AllocateAllEntries_Test_vtable {
        destroy: ConstantArrayBuilderTest_AllocateAllEntries_Test::dtor,
        delete: |p0| unsafe {
            ConstantArrayBuilderTest_AllocateAllEntries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantArrayBuilderTest_AllocateAllEntries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantArrayBuilderTest_AllocateAllEntries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantArrayBuilderTest::ctor(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantArrayBuilderTest_AllocateAllEntries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        let mut ast_factory = rt::room!(AstValueFactory);
        AstValueFactory::ctor(
            &raw mut ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
            HashSeed::new_Isolate_ptr(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
        );
        let _ast_factory = rt::guard(&raw mut ast_factory);
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k16BitCapacity {
            ConstantArrayBuilder::Insert(builder, i as f64 + 0.5);
            i = i.wrapping_add(1);
        }
        let _cmp = CmpEQImpl_usize_usize(ConstantArrayBuilder::size(builder), ConstantArrayBuilderTest::k16BitCapacity);
        rt::check!(_cmp, V8_Fatal, c"builder.size() == k16BitCapacity");
        AstValueFactory::Internalize_Isolate(
            &raw mut ast_factory,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k16BitCapacity {
            let _cmp = CmpEQImpl_f64_f64(
                HeapNumber::value(
                    Cast_HeapNumber_Object_Handle(
                        ConstantArrayBuilder::At_Isolate(
                            builder,
                            i,
                            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                        )
                        .ToHandleChecked(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .op_arrow(),
                ),
                i as f64 + 0.5,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"Cast<HeapNumber>(builder.At(i, isolate()).ToHandleChecked())->value() == i + 0.5"
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static ConstantArrayBuilderTest_AllocateAllEntries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConstantArrayBuilderTest_AllocateAllEntries_Test_test_info_() {
    *ConstantArrayBuilderTest_AllocateAllEntries_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_318b_1318b);
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateAllEntries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver_ConstantArrayBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver_ConstantArrayBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                35,
            ),
            __Cr_unique_ptr_318b_1318b::release({
                *t_4.p() = make_unique_3d45();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTest_AllocateAllEntries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilderTest::dtor(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_ToFixedArray_Test {
    pub base: ConstantArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_ToFixedArray_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest_ToFixedArray_Test),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest_ToFixedArray_Test),
    pub SetUp: unsafe fn(*mut ConstantArrayBuilderTest_ToFixedArray_Test),
    pub TearDown: unsafe fn(*mut ConstantArrayBuilderTest_ToFixedArray_Test),
    pub TestBody: unsafe fn(*mut ConstantArrayBuilderTest_ToFixedArray_Test),
    pub Setup: unsafe fn(*mut ConstantArrayBuilderTest_ToFixedArray_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantArrayBuilderTest_ToFixedArray_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTest_ToFixedArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTest_ToFixedArray_Test_vtable {
        destroy: ConstantArrayBuilderTest_ToFixedArray_Test::dtor,
        delete: |p0| unsafe {
            ConstantArrayBuilderTest_ToFixedArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantArrayBuilderTest_ToFixedArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantArrayBuilderTest_ToFixedArray_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantArrayBuilderTest::ctor(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantArrayBuilderTest_ToFixedArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        for i in 0..ConstantArrayBuilderTest_ToFixedArray_Test_TestBody_kNumberOfElements {
            ConstantArrayBuilder::Insert(builder, i as f64 + 0.5);
        }
        let constant_array =
            DirectHandle_TrustedFixedArray::new_TrustedFixedArray(ConstantArrayBuilder::ToFixedArray_Isolate(
                builder,
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kNumberOfElements".as_ptr(),
                c"constant_array->length().value()".as_ptr(),
                ConstantArrayBuilderTest_ToFixedArray_Test_TestBody_kNumberOfElements_.p(),
                SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
                    &raw const (*constant_array.op_arrow().op_arrow().op_arrow()).base.base,
                )),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut i: u32 = 0;
        while i < ConstantArrayBuilderTest_ToFixedArray_Test_TestBody_kNumberOfElements {
            let actual = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_bb52::get(
                    constant_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                    i,
                ),
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
            );
            let expected = DirectHandle_Object::new_Object(
                ConstantArrayBuilder::At_Isolate(
                    builder,
                    i as usize,
                    internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                )
                .ToHandleChecked(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_f64_f64(
                    &raw mut gtest_ar,
                    c"Object::NumberValue(*expected)".as_ptr(),
                    c"Object::NumberValue(*actual)".as_ptr(),
                    &Object::NumberValue_Tagged_Object(expected.op_deref()),
                    &Object::NumberValue_Tagged_Object(actual.op_deref()),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = Message::op_shl_u32(
                            Message::testing_op_shl_i8_array_i8_array_ref_132_6f425(
                                t_4.live(),
                                c"Failure at index ".as_ptr() as *const [i8; 18],
                            ),
                            i,
                        ) as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            63,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static ConstantArrayBuilderTest_ToFixedArray_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConstantArrayBuilderTest_ToFixedArray_Test_test_info_() {
    *ConstantArrayBuilderTest_ToFixedArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bec5);
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToFixedArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver_ConstantArrayBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver_ConstantArrayBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                51,
            ),
            unique_ptr_bec5::release({
                *t_4.p() = __Cr_make_unique_c7ac_712_0c7ac();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTest_ToFixedArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilderTest::dtor(this as *mut ConstantArrayBuilderTest); }
}

pub const ConstantArrayBuilderTest_ToFixedArray_Test_TestBody_kNumberOfElements: u32 = 37;

pub static ConstantArrayBuilderTest_ToFixedArray_Test_TestBody_kNumberOfElements_: rt::Const<u32> =
    rt::Const::new(ConstantArrayBuilderTest_ToFixedArray_Test_TestBody_kNumberOfElements);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_ToLargeFixedArray_Test {
    pub base: ConstantArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_ToLargeFixedArray_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest_ToLargeFixedArray_Test),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest_ToLargeFixedArray_Test),
    pub SetUp: unsafe fn(*mut ConstantArrayBuilderTest_ToLargeFixedArray_Test),
    pub TearDown: unsafe fn(*mut ConstantArrayBuilderTest_ToLargeFixedArray_Test),
    pub TestBody: unsafe fn(*mut ConstantArrayBuilderTest_ToLargeFixedArray_Test),
    pub Setup:
        unsafe fn(*mut ConstantArrayBuilderTest_ToLargeFixedArray_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantArrayBuilderTest_ToLargeFixedArray_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTest_ToLargeFixedArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTest_ToLargeFixedArray_Test_vtable {
        destroy: ConstantArrayBuilderTest_ToLargeFixedArray_Test::dtor,
        delete: |p0| unsafe {
            ConstantArrayBuilderTest_ToLargeFixedArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantArrayBuilderTest_ToLargeFixedArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantArrayBuilderTest_ToLargeFixedArray_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantArrayBuilderTest::ctor(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantArrayBuilderTest_ToLargeFixedArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        for i in 0..ConstantArrayBuilderTest_ToLargeFixedArray_Test_TestBody_kNumberOfElements {
            ConstantArrayBuilder::Insert(builder, i as f64 + 0.5);
        }
        let constant_array =
            DirectHandle_TrustedFixedArray::new_TrustedFixedArray(ConstantArrayBuilder::ToFixedArray_Isolate(
                builder,
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kNumberOfElements".as_ptr(),
                c"constant_array->length().value()".as_ptr(),
                ConstantArrayBuilderTest_ToLargeFixedArray_Test_TestBody_kNumberOfElements_.p(),
                SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
                    &raw const (*constant_array.op_arrow().op_arrow().op_arrow()).base.base,
                )),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut i: u32 = 0;
        while i < ConstantArrayBuilderTest_ToLargeFixedArray_Test_TestBody_kNumberOfElements {
            let actual = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_bb52::get(
                    constant_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                    i,
                ),
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
            );
            let expected = DirectHandle_Object::new_Object(
                ConstantArrayBuilder::At_Isolate(
                    builder,
                    i as usize,
                    internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                )
                .ToHandleChecked(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_f64_f64(
                    &raw mut gtest_ar,
                    c"Object::NumberValue(*expected)".as_ptr(),
                    c"Object::NumberValue(*actual)".as_ptr(),
                    &Object::NumberValue_Tagged_Object(expected.op_deref()),
                    &Object::NumberValue_Tagged_Object(actual.op_deref()),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = Message::op_shl_u32(
                            Message::testing_op_shl_i8_array_i8_array_ref_132_6f425(
                                t_4.live(),
                                c"Failure at index ".as_ptr() as *const [i8; 18],
                            ),
                            i,
                        ) as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            80,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static ConstantArrayBuilderTest_ToLargeFixedArray_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConstantArrayBuilderTest_ToLargeFixedArray_Test_test_info_() {
    *ConstantArrayBuilderTest_ToLargeFixedArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ee2);
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToLargeFixedArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver_ConstantArrayBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver_ConstantArrayBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                68,
            ),
            unique_ptr_3ee2::release({
                *t_4.p() = make_unique_d9cb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTest_ToLargeFixedArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilderTest::dtor(this as *mut ConstantArrayBuilderTest); }
}

pub const ConstantArrayBuilderTest_ToLargeFixedArray_Test_TestBody_kNumberOfElements: u32 = 37373;

pub static ConstantArrayBuilderTest_ToLargeFixedArray_Test_TestBody_kNumberOfElements_: rt::Const<u32> =
    rt::Const::new(ConstantArrayBuilderTest_ToLargeFixedArray_Test_TestBody_kNumberOfElements);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test {
    pub base: ConstantArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test),
    pub SetUp: unsafe fn(*mut ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test),
    pub TearDown: unsafe fn(*mut ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test),
    pub TestBody: unsafe fn(*mut ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test),
    pub Setup: unsafe fn(
        *mut ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_vtable {
        destroy: ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test::dtor,
        delete: |p0| unsafe {
            ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantArrayBuilderTest::ctor(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        let mut ast_factory = rt::room!(AstValueFactory);
        AstValueFactory::ctor(
            &raw mut ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
            HashSeed::new_Isolate_ptr(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
        );
        let _ast_factory = rt::guard(&raw mut ast_factory);
        for i in 0..ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_TestBody_kNumberOfElements {
            ConstantArrayBuilder::CommitReservedEntry(
                builder,
                ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone),
                Smi::FromInt(i as i32),
            );
        }
        AstValueFactory::Internalize_Isolate(
            &raw mut ast_factory,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        let constant_array =
            DirectHandle_TrustedFixedArray::new_TrustedFixedArray(ConstantArrayBuilder::ToFixedArray_Isolate(
                builder,
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kNumberOfElements".as_ptr(),
                c"constant_array->length().value()".as_ptr(),
                ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_TestBody_kNumberOfElements_.p(),
                SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
                    &raw const (*constant_array.op_arrow().op_arrow().op_arrow()).base.base,
                )),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut i: u32 = 0;
        while i < ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_TestBody_kNumberOfElements {
            let actual = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_bb52::get(
                    constant_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                    i,
                ),
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
            );
            let expected = DirectHandle_Object::new_Object(
                ConstantArrayBuilder::At_Isolate(
                    builder,
                    i as usize,
                    internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                )
                .ToHandleChecked(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_f64_f64(
                    &raw mut gtest_ar,
                    c"Object::NumberValue(*expected)".as_ptr(),
                    c"Object::NumberValue(*actual)".as_ptr(),
                    &Object::NumberValue_Tagged_Object(expected.op_deref()),
                    &Object::NumberValue_Tagged_Object(actual.op_deref()),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = Message::op_shl_u32(
                            Message::testing_op_shl_i8_array_i8_array_ref_132_6f425(
                                t_4.live(),
                                c"Failure at index ".as_ptr() as *const [i8; 18],
                            ),
                            i,
                        ) as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            100,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_test_info_() {
    *ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7843);
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToLargeFixedArrayWithReservations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver_ConstantArrayBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver_ConstantArrayBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_7843::release({
                *t_4.p() = make_unique_30ff();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilderTest::dtor(this as *mut ConstantArrayBuilderTest); }
}

pub const ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_TestBody_kNumberOfElements: u32 = 37373;

pub static ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_TestBody_kNumberOfElements_: rt::Const<u32> =
    rt::Const::new(ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_TestBody_kNumberOfElements);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test {
    pub base: ConstantArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test),
    pub SetUp: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test),
    pub TearDown: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test),
    pub TestBody: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test),
    pub Setup: unsafe fn(
        *mut ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test_vtable {
        destroy: ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test::dtor,
        delete: |p0| unsafe {
            ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantArrayBuilderTest::ctor(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut reserved: usize = 1;
        while reserved < ConstantArrayBuilderTest::k8BitCapacity {
            {
                rt::large!(builder, ConstantArrayBuilder);
                ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
                let _builder = rt::guard(builder);
                let mut ast_factory = rt::room!(AstValueFactory);
                AstValueFactory::ctor(
                    &raw mut ast_factory,
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    Isolate::ast_string_constants(internal_TestWithIsolate::isolate(
                        this as *const internal_TestWithIsolate,
                    )),
                    HashSeed::new_Isolate_ptr(internal_TestWithIsolate::isolate(
                        this as *const internal_TestWithIsolate,
                    )),
                );
                let _ast_factory = rt::guard(&raw mut ast_factory);
                for _ in 0..reserved {
                    let operand_size = ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone);
                    let _cmp = CmpEQImpl_OperandSize_OperandSize(operand_size, operand_size::kByte);
                    rt::check!(_cmp, V8_Fatal, c"operand_size == OperandSize::kByte");
                }
                let mut i: usize = 0;
                while i < 2 * ConstantArrayBuilderTest::k8BitCapacity {
                    ConstantArrayBuilder::CommitReservedEntry(
                        builder,
                        ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone),
                        Smi::FromInt(i as i32),
                    );
                    if i.wrapping_add(reserved) < ConstantArrayBuilderTest::k8BitCapacity {
                        let _cmp = CmpLEImpl_usize_usize(
                            ConstantArrayBuilder::size(builder),
                            ConstantArrayBuilderTest::k8BitCapacity,
                        );
                        rt::check!(_cmp, V8_Fatal, c"builder.size() <= k8BitCapacity");
                        let _cmp = CmpEQImpl_usize_usize(ConstantArrayBuilder::size(builder), i.wrapping_add(1));
                        rt::check!(_cmp, V8_Fatal, c"builder.size() == i + 1");
                    } else {
                        let _cmp = CmpGEImpl_usize_usize(
                            ConstantArrayBuilder::size(builder),
                            ConstantArrayBuilderTest::k8BitCapacity,
                        );
                        rt::check!(_cmp, V8_Fatal, c"builder.size() >= k8BitCapacity");
                        let _cmp = CmpEQImpl_usize_usize(
                            ConstantArrayBuilder::size(builder),
                            i.wrapping_add(reserved).wrapping_add(1),
                        );
                        rt::check!(_cmp, V8_Fatal, c"builder.size() == i + reserved + 1");
                    }
                    i = i.wrapping_add(1);
                }
                let _cmp = CmpEQImpl_usize_usize(
                    ConstantArrayBuilder::size(builder),
                    (2 * ConstantArrayBuilderTest::k8BitCapacity).wrapping_add(reserved),
                );
                rt::check!(_cmp, V8_Fatal, c"builder.size() == 2 * k8BitCapacity + reserved");
                let duplicates_in_idx8_space: usize =
                    reserved.min(ConstantArrayBuilderTest::k8BitCapacity.wrapping_sub(reserved));
                for i in 0..duplicates_in_idx8_space {
                    ConstantArrayBuilder::CommitReservedEntry(builder, operand_size::kByte, Smi::FromInt(i as i32));
                }
                // Now make reservations, and commit them with unique entries.
                for _ in 0..duplicates_in_idx8_space {
                    let operand_size = ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone);
                    let _cmp = CmpEQImpl_OperandSize_OperandSize(operand_size, operand_size::kByte);
                    rt::check!(_cmp, V8_Fatal, c"operand_size == OperandSize::kByte");
                }
                for i in 0..duplicates_in_idx8_space {
                    let value = Smi::FromInt((2 * ConstantArrayBuilderTest::k8BitCapacity).wrapping_add(i) as i32);
                    let index = ConstantArrayBuilder::CommitReservedEntry(builder, operand_size::kByte, value);
                    let _cmp = CmpEQImpl_usize_usize(
                        index,
                        ConstantArrayBuilderTest::k8BitCapacity.wrapping_sub(reserved).wrapping_add(i),
                    );
                    rt::check!(_cmp, V8_Fatal, c"index == k8BitCapacity - reserved + i");
                }
                // Clear any remaining uncommited reservations.
                for _ in 0..reserved.wrapping_sub(duplicates_in_idx8_space) {
                    ConstantArrayBuilder::DiscardReservedEntry(builder, operand_size::kByte);
                }
                AstValueFactory::Internalize_Isolate(
                    &raw mut ast_factory,
                    internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                );
                let constant_array =
                    DirectHandle_TrustedFixedArray::new_TrustedFixedArray(ConstantArrayBuilder::ToFixedArray_Isolate(
                        builder,
                        internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                    ));
                let _cmp = CmpEQImpl_u32_u32(
                    *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
                        &raw const (*constant_array.op_arrow().op_arrow().op_arrow()).base.base,
                    )),
                    (2 * ConstantArrayBuilderTest::k8BitCapacity).wrapping_add(reserved) as u32,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"constant_array->length().value() == static_cast<uint32_t>(2 * k8BitCapacity + reserved)"
                );
                // Check all committed values match expected
                let mut i: usize = 0;
                while i < ConstantArrayBuilderTest::k8BitCapacity.wrapping_sub(reserved) {
                    let value = TaggedArrayBase_bb52::get(
                        constant_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                        i as u32,
                    );
                    let smi = Smi::FromInt(i as i32);
                    rt::check!(
                        Object::SameValue(value, Tagged_Object::new_TaggedImpl_1_usize(smi.base)),
                        V8_Fatal,
                        c"Object::SameValue(value, smi)"
                    );
                    i = i.wrapping_add(1);
                }
                let mut i: usize = ConstantArrayBuilderTest::k8BitCapacity;
                while i < (2 * ConstantArrayBuilderTest::k8BitCapacity).wrapping_add(reserved) {
                    let value = TaggedArrayBase_bb52::get(
                        constant_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                        i as u32,
                    );
                    let smi = Smi::FromInt(i.wrapping_sub(reserved) as i32);
                    rt::check!(
                        Object::SameValue(value, Tagged_Object::new_TaggedImpl_1_usize(smi.base)),
                        V8_Fatal,
                        c"Object::SameValue(value, smi)"
                    );
                    i = i.wrapping_add(1);
                }
            }
            reserved = reserved.wrapping_mul(3);
        }
    }
}

pub static ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test_test_info_() {
    *ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac45);
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateEntriesWithIdx8Reservations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver_ConstantArrayBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver_ConstantArrayBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                105,
            ),
            unique_ptr_ac45::release({
                *t_4.p() = make_unique_92cd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilderTest::dtor(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test {
    pub base: ConstantArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test),
    pub SetUp: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test),
    pub TearDown: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test),
    pub TestBody: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test),
    pub Setup: unsafe fn(
        *mut ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test_vtable {
        destroy: ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test::dtor,
        delete: |p0| unsafe {
            ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantArrayBuilderTest::ctor(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut reserved: usize = 1;
        while reserved < ConstantArrayBuilderTest::k8BitCapacity {
            {
                rt::large!(builder, ConstantArrayBuilder);
                ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
                let _builder = rt::guard(builder);
                let mut ast_factory = rt::room!(AstValueFactory);
                AstValueFactory::ctor(
                    &raw mut ast_factory,
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    Isolate::ast_string_constants(internal_TestWithIsolate::isolate(
                        this as *const internal_TestWithIsolate,
                    )),
                    HashSeed::new_Isolate_ptr(internal_TestWithIsolate::isolate(
                        this as *const internal_TestWithIsolate,
                    )),
                );
                let _ast_factory = rt::guard(&raw mut ast_factory);
                let mut i: usize = 0;
                while i < ConstantArrayBuilderTest::k8BitCapacity {
                    ConstantArrayBuilder::CommitReservedEntry(
                        builder,
                        ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone),
                        Smi::FromInt(i as i32),
                    );
                    let _cmp = CmpEQImpl_usize_usize(ConstantArrayBuilder::size(builder), i.wrapping_add(1));
                    rt::check!(_cmp, V8_Fatal, c"builder.size() == i + 1");
                    i = i.wrapping_add(1);
                }
                for _ in 0..reserved {
                    let operand_size = ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone);
                    let _cmp = CmpEQImpl_OperandSize_OperandSize(operand_size, operand_size::kShort);
                    rt::check!(_cmp, V8_Fatal, c"operand_size == OperandSize::kShort");
                    let _cmp = CmpEQImpl_usize_usize(
                        ConstantArrayBuilder::size(builder),
                        ConstantArrayBuilderTest::k8BitCapacity,
                    );
                    rt::check!(_cmp, V8_Fatal, c"builder.size() == k8BitCapacity");
                }
                for _ in 0..reserved {
                    ConstantArrayBuilder::DiscardReservedEntry(builder, operand_size::kShort);
                    let _cmp = CmpEQImpl_usize_usize(
                        ConstantArrayBuilder::size(builder),
                        ConstantArrayBuilderTest::k8BitCapacity,
                    );
                    rt::check!(_cmp, V8_Fatal, c"builder.size() == k8BitCapacity");
                }
                for i in 0..reserved {
                    let operand_size = ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone);
                    let _cmp = CmpEQImpl_OperandSize_OperandSize(operand_size, operand_size::kShort);
                    rt::check!(_cmp, V8_Fatal, c"operand_size == OperandSize::kShort");
                    ConstantArrayBuilder::CommitReservedEntry(builder, operand_size, Smi::FromInt(i as i32));
                    let _cmp = CmpEQImpl_usize_usize(
                        ConstantArrayBuilder::size(builder),
                        ConstantArrayBuilderTest::k8BitCapacity,
                    );
                    rt::check!(_cmp, V8_Fatal, c"builder.size() == k8BitCapacity");
                }
                let mut i: usize = ConstantArrayBuilderTest::k8BitCapacity;
                while i < ConstantArrayBuilderTest::k8BitCapacity.wrapping_add(reserved) {
                    let operand_size = ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone);
                    let _cmp = CmpEQImpl_OperandSize_OperandSize(operand_size, operand_size::kShort);
                    rt::check!(_cmp, V8_Fatal, c"operand_size == OperandSize::kShort");
                    ConstantArrayBuilder::CommitReservedEntry(builder, operand_size, Smi::FromInt(i as i32));
                    let _cmp = CmpEQImpl_usize_usize(ConstantArrayBuilder::size(builder), i.wrapping_add(1));
                    rt::check!(_cmp, V8_Fatal, c"builder.size() == i + 1");
                    i = i.wrapping_add(1);
                }
                AstValueFactory::Internalize_Isolate(
                    &raw mut ast_factory,
                    internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                );
                let constant_array =
                    DirectHandle_TrustedFixedArray::new_TrustedFixedArray(ConstantArrayBuilder::ToFixedArray_Isolate(
                        builder,
                        internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                    ));
                let _cmp = CmpEQImpl_u32_u32(
                    *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
                        &raw const (*constant_array.op_arrow().op_arrow().op_arrow()).base.base,
                    )),
                    ConstantArrayBuilderTest::k8BitCapacity.wrapping_add(reserved) as u32,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"constant_array->length().value() == static_cast<uint32_t>(k8BitCapacity + reserved)"
                );
                let mut i: usize = 0;
                while i < ConstantArrayBuilderTest::k8BitCapacity.wrapping_add(reserved) {
                    let value = TaggedArrayBase_bb52::get(
                        constant_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                        i as u32,
                    );
                    rt::check!(
                        Object::SameValue(
                            value,
                            FactoryBase_Factory::NewNumberFromSize_0(
                                Isolate::factory(internal_TestWithIsolate::isolate(
                                    this as *const internal_TestWithIsolate
                                )) as *mut FactoryBase_Factory,
                                i
                            )
                            .op_deref()
                            .base
                        ),
                        V8_Fatal,
                        c"Object::SameValue(value, *isolate()->factory()->NewNumberFromSize(i))"
                    );
                    i = i.wrapping_add(1);
                }
            }
            reserved = reserved.wrapping_mul(3);
        }
    }
}

pub static ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test_test_info_() {
    *ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_30f9);
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateEntriesWithWideReservations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    173,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver_ConstantArrayBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                173,
            ),
            SuiteApiResolver_ConstantArrayBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                173,
            ),
            unique_ptr_30f9::release({
                *t_4.p() = make_unique_814d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilderTest::dtor(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test {
    pub base: ConstantArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test),
    pub SetUp: unsafe fn(*mut ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test),
    pub TearDown: unsafe fn(*mut ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test),
    pub TestBody: unsafe fn(*mut ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test),
    pub Setup: unsafe fn(
        *mut ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test_vtable {
        destroy: ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test::dtor,
        delete: |p0| unsafe {
            ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantArrayBuilderTest::ctor(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        let mut ast_factory = rt::room!(AstValueFactory);
        AstValueFactory::ctor(
            &raw mut ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
            HashSeed::new_Isolate_ptr(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
        );
        let _ast_factory = rt::guard(&raw mut ast_factory);
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k8BitCapacity {
            let operand_size = ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone);
            let _cmp = CmpEQImpl_OperandSize_OperandSize(operand_size::kByte, operand_size);
            rt::check!(_cmp, V8_Fatal, c"OperandSize::kByte == operand_size");
            let _cmp = CmpEQImpl_usize_u32(ConstantArrayBuilder::size(builder), 0);
            rt::check!(_cmp, V8_Fatal, c"builder.size() == 0u");
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k8BitCapacity {
            ConstantArrayBuilder::CommitReservedEntry(
                builder,
                ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone),
                Smi::FromInt(i as i32),
            );
            let _cmp = CmpEQImpl_usize_usize(
                ConstantArrayBuilder::size(builder),
                i.wrapping_add(ConstantArrayBuilderTest::k8BitCapacity).wrapping_add(1),
            );
            rt::check!(_cmp, V8_Fatal, c"builder.size() == i + k8BitCapacity + 1");
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k8BitCapacity {
            ConstantArrayBuilder::CommitReservedEntry(builder, operand_size::kByte, Smi::FromInt(i as i32));
            let _cmp =
                CmpEQImpl_usize_usize(ConstantArrayBuilder::size(builder), 2 * ConstantArrayBuilderTest::k8BitCapacity);
            rt::check!(_cmp, V8_Fatal, c"builder.size() == 2 * k8BitCapacity");
            i = i.wrapping_add(1);
        }
        AstValueFactory::Internalize_Isolate(
            &raw mut ast_factory,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        let constant_array =
            DirectHandle_TrustedFixedArray::new_TrustedFixedArray(ConstantArrayBuilder::ToFixedArray_Isolate(
                builder,
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
            ));
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
                &raw const (*constant_array.op_arrow().op_arrow().op_arrow()).base.base,
            )),
            (2 * ConstantArrayBuilderTest::k8BitCapacity) as u32,
        );
        rt::check!(_cmp, V8_Fatal, c"constant_array->length().value() == static_cast<uint32_t>(2 * k8BitCapacity)");
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k8BitCapacity {
            let original = TaggedArrayBase_bb52::get(
                constant_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                ConstantArrayBuilderTest::k8BitCapacity.wrapping_add(i) as u32,
            );
            let duplicate = TaggedArrayBase_bb52::get(
                constant_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                i as u32,
            );
            rt::check!(Object::SameValue(original, duplicate), V8_Fatal, c"Object::SameValue(original, duplicate)");
            let reference =
                DirectHandle_Object::new_Number_DirectHandle_Number(FactoryBase_Factory::NewNumberFromSize_0(
                    Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                        as *mut FactoryBase_Factory,
                    i,
                ));
            rt::check!(
                Object::SameValue(original, reference.op_deref()),
                V8_Fatal,
                c"Object::SameValue(original, *reference)"
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test_test_info_() {
    *ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f478);
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GapFilledWhenLowReservationCommitted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    220,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver_ConstantArrayBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                220,
            ),
            SuiteApiResolver_ConstantArrayBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                220,
            ),
            unique_ptr_f478::release({
                *t_4.p() = __Cr_make_unique_1ef4_712_a1ef4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilderTest::dtor(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test {
    pub base: ConstantArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test),
    pub SetUp: unsafe fn(*mut ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test),
    pub TearDown: unsafe fn(*mut ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test),
    pub TestBody: unsafe fn(*mut ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test),
    pub Setup: unsafe fn(
        *mut ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test_vtable {
        destroy: ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test::dtor,
        delete: |p0| unsafe {
            ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantArrayBuilderTest::ctor(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k8BitCapacity {
            let operand_size = ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone);
            let _cmp = CmpEQImpl_OperandSize_OperandSize(operand_size::kByte, operand_size);
            rt::check!(_cmp, V8_Fatal, c"OperandSize::kByte == operand_size");
            let _cmp = CmpEQImpl_usize_u32(ConstantArrayBuilder::size(builder), 0);
            rt::check!(_cmp, V8_Fatal, c"builder.size() == 0u");
            i = i.wrapping_add(1);
        }
        rt::large!(values, [f64; 256]);
        for i in 0..ConstantArrayBuilderTest::k8BitCapacity {
            *(values as *mut f64).add(i) = i as f64 + 0.5;
        }
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k8BitCapacity {
            ConstantArrayBuilder::Insert(builder, *(values as *mut f64).add(i));
            let _cmp = CmpEQImpl_usize_usize(
                ConstantArrayBuilder::size(builder),
                i.wrapping_add(ConstantArrayBuilderTest::k8BitCapacity).wrapping_add(1),
            );
            rt::check!(_cmp, V8_Fatal, c"builder.size() == i + k8BitCapacity + 1");
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k8BitCapacity {
            ConstantArrayBuilder::DiscardReservedEntry(builder, operand_size::kByte);
            ConstantArrayBuilder::Insert(builder, *(values as *mut f64).add(i));
            let _cmp =
                CmpEQImpl_usize_usize(ConstantArrayBuilder::size(builder), 2 * ConstantArrayBuilderTest::k8BitCapacity);
            rt::check!(_cmp, V8_Fatal, c"builder.size() == 2 * k8BitCapacity");
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k8BitCapacity {
            let reference = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                    as *mut FactoryBase_Factory,
                i as f64 + 0.5,
            ));
            let original = DirectHandle_Object::new_Object(
                ConstantArrayBuilder::At_Isolate(
                    builder,
                    ConstantArrayBuilderTest::k8BitCapacity.wrapping_add(i),
                    internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                )
                .ToHandleChecked(),
            );
            rt::check!(
                Object::SameValue(original.op_deref(), reference.op_deref()),
                V8_Fatal,
                c"Object::SameValue(*original, *reference)"
            );
            let duplicate = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(ConstantArrayBuilder::At_Isolate(
                builder,
                i,
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
            ));
            rt::check!(duplicate.is_null(), V8_Fatal, c"duplicate.is_null()");
            i = i.wrapping_add(1);
        }
    }
}

pub static ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test_test_info_() {
    *ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c2e5);
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GapNotFilledWhenLowReservationDiscarded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    254,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver_ConstantArrayBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                254,
            ),
            SuiteApiResolver_ConstantArrayBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                254,
            ),
            unique_ptr_c2e5::release({
                *t_4.p() = __Cr_make_unique_659a_712_6659a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilderTest::dtor(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_HolesWithUnusedReservations_Test {
    pub base: ConstantArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest_HolesWithUnusedReservations_Test),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest_HolesWithUnusedReservations_Test),
    pub SetUp: unsafe fn(*mut ConstantArrayBuilderTest_HolesWithUnusedReservations_Test),
    pub TearDown: unsafe fn(*mut ConstantArrayBuilderTest_HolesWithUnusedReservations_Test),
    pub TestBody: unsafe fn(*mut ConstantArrayBuilderTest_HolesWithUnusedReservations_Test),
    pub Setup: unsafe fn(
        *mut ConstantArrayBuilderTest_HolesWithUnusedReservations_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_vtable {
        destroy: ConstantArrayBuilderTest_HolesWithUnusedReservations_Test::dtor,
        delete: |p0| unsafe {
            ConstantArrayBuilderTest_HolesWithUnusedReservations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantArrayBuilderTest_HolesWithUnusedReservations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantArrayBuilderTest_HolesWithUnusedReservations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantArrayBuilderTest::ctor(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        let mut ast_factory = rt::room!(AstValueFactory);
        AstValueFactory::ctor(
            &raw mut ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
            HashSeed::new_Isolate_ptr(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
        );
        let _ast_factory = rt::guard(&raw mut ast_factory);
        let mut i: u32 = 0;
        while i < *ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_kNumberOfHoles.p() {
            let _cmp = CmpEQImpl_OperandSize_OperandSize(
                ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone),
                operand_size::kByte,
            );
            rt::check!(_cmp, V8_Fatal, c"builder.CreateReservedEntry() == OperandSize::kByte");
            i = i.wrapping_add(1);
        }
        // Values are placed before the reserved entries in the same slice.
        let mut i: u32 = 0;
        while i
            < (*ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_k8BitCapacity.p())
                .wrapping_sub(*ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_kNumberOfHoles.p())
        {
            let _cmp = CmpEQImpl_usize_usize(ConstantArrayBuilder::Insert(builder, i as f64 + 0.5), i as usize);
            rt::check!(_cmp, V8_Fatal, c"builder.Insert(i + 0.5) == static_cast<size_t>(i)");
            i = i.wrapping_add(1);
        }
        let _cmp = CmpEQImpl_usize_u32(
            ConstantArrayBuilder::Insert(
                builder,
                *ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_k8BitCapacity.p() as f64 + 0.5,
            ),
            *ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_k8BitCapacity.p(),
        );
        rt::check!(_cmp, V8_Fatal, c"builder.Insert(k8BitCapacity + 0.5) == k8BitCapacity");
        // Discard the reserved entries.
        let mut i: u32 = 0;
        while i < *ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_kNumberOfHoles.p() {
            ConstantArrayBuilder::DiscardReservedEntry(builder, operand_size::kByte);
            i = i.wrapping_add(1);
        }
        AstValueFactory::Internalize_Isolate(
            &raw mut ast_factory,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        let constant_array =
            DirectHandle_TrustedFixedArray::new_TrustedFixedArray(ConstantArrayBuilder::ToFixedArray_Isolate(
                builder,
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
            ));
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
                &raw const (*constant_array.op_arrow().op_arrow().op_arrow()).base.base,
            )),
            (*ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_k8BitCapacity.p()).wrapping_add(1),
        );
        rt::check!(_cmp, V8_Fatal, c"constant_array->length().value() == k8BitCapacity + 1");
        let mut i = *ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_kNumberOfHoles.p();
        while i < *ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_k8BitCapacity.p() {
            rt::check!(
                Object::SameValue(
                    TaggedArrayBase_bb52::get(
                        constant_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                        i
                    ),
                    Tagged_Object::new_TaggedImpl_1_usize(
                        FactoryBase_Factory::the_hole_value(Isolate::factory(internal_TestWithIsolate::isolate(
                            this as *const internal_TestWithIsolate
                        )) as *mut FactoryBase_Factory)
                        .op_deref()
                        .base
                        .base
                    )
                ),
                V8_Fatal,
                c"Object::SameValue(constant_array->get(i), *isolate()->factory()->the_hole_value())"
            );
            i = i.wrapping_add(1);
        }
        let _cmp = CmpNEImpl_4825(
            TaggedArrayBase_bb52::get(
                constant_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                (*ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_kNumberOfHoles.p())
                    .wrapping_sub(1),
            ),
            FactoryBase_Factory::the_hole_value(Isolate::factory(internal_TestWithIsolate::isolate(
                this as *const internal_TestWithIsolate,
            )) as *mut FactoryBase_Factory)
            .op_deref(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"constant_array->get(kNumberOfHoles - 1) != *isolate()->factory()->the_hole_value()"
        );
        let _cmp = CmpNEImpl_4825(
            TaggedArrayBase_bb52::get(
                constant_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                *ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_k8BitCapacity.p(),
            ),
            FactoryBase_Factory::the_hole_value(Isolate::factory(internal_TestWithIsolate::isolate(
                this as *const internal_TestWithIsolate,
            )) as *mut FactoryBase_Factory)
            .op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"constant_array->get(k8BitCapacity) != *isolate()->factory()->the_hole_value()");
    }
}

pub static ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_test_info_() {
    *ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f01c);
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HolesWithUnusedReservations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    285,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver_ConstantArrayBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver_ConstantArrayBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                285,
            ),
            unique_ptr_f01c::release({
                *t_4.p() = make_unique_0031();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTest_HolesWithUnusedReservations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilderTest::dtor(this as *mut ConstantArrayBuilderTest); }
}

pub static ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_kNumberOfHoles: rt::Global<u32> =
    rt::Global::new(128);

pub static ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_k8BitCapacity: rt::Global<u32> =
    rt::Global::new(ConstantArrayBuilder::k8BitCapacity as u32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_ReservationsAtAllScales_Test {
    pub base: ConstantArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_ReservationsAtAllScales_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest_ReservationsAtAllScales_Test),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest_ReservationsAtAllScales_Test),
    pub SetUp: unsafe fn(*mut ConstantArrayBuilderTest_ReservationsAtAllScales_Test),
    pub TearDown: unsafe fn(*mut ConstantArrayBuilderTest_ReservationsAtAllScales_Test),
    pub TestBody: unsafe fn(*mut ConstantArrayBuilderTest_ReservationsAtAllScales_Test),
    pub Setup: unsafe fn(
        *mut ConstantArrayBuilderTest_ReservationsAtAllScales_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantArrayBuilderTest_ReservationsAtAllScales_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTest_ReservationsAtAllScales_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTest_ReservationsAtAllScales_Test_vtable {
        destroy: ConstantArrayBuilderTest_ReservationsAtAllScales_Test::dtor,
        delete: |p0| unsafe {
            ConstantArrayBuilderTest_ReservationsAtAllScales_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantArrayBuilderTest_ReservationsAtAllScales_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantArrayBuilderTest_ReservationsAtAllScales_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantArrayBuilderTest::ctor(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantArrayBuilderTest_ReservationsAtAllScales_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        let mut ast_factory = rt::room!(AstValueFactory);
        AstValueFactory::ctor(
            &raw mut ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
            HashSeed::new_Isolate_ptr(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
        );
        let _ast_factory = rt::guard(&raw mut ast_factory);
        for _ in 0..256i32 {
            let _cmp = CmpEQImpl_OperandSize_OperandSize(
                ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone),
                operand_size::kByte,
            );
            rt::check!(_cmp, V8_Fatal, c"builder.CreateReservedEntry() == OperandSize::kByte");
        }
        for _ in 256..65536i32 {
            let _cmp = CmpEQImpl_OperandSize_OperandSize(
                ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone),
                operand_size::kShort,
            );
            rt::check!(_cmp, V8_Fatal, c"builder.CreateReservedEntry() == OperandSize::kShort");
        }
        for _ in 65536..131072i32 {
            let _cmp = CmpEQImpl_OperandSize_OperandSize(
                ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone),
                operand_size::kQuad,
            );
            rt::check!(_cmp, V8_Fatal, c"builder.CreateReservedEntry() == OperandSize::kQuad");
        }
        let _cmp = CmpEQImpl_usize_u32(
            ConstantArrayBuilder::CommitReservedEntry(builder, operand_size::kByte, Smi::FromInt(1)),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"builder.CommitReservedEntry(OperandSize::kByte, Smi::FromInt(1)) == 0u");
        let _cmp = CmpEQImpl_usize_u32(
            ConstantArrayBuilder::CommitReservedEntry(builder, operand_size::kShort, Smi::FromInt(2)),
            256,
        );
        rt::check!(_cmp, V8_Fatal, c"builder.CommitReservedEntry(OperandSize::kShort, Smi::FromInt(2)) == 256u");
        let _cmp = CmpEQImpl_usize_u32(
            ConstantArrayBuilder::CommitReservedEntry(builder, operand_size::kQuad, Smi::FromInt(3)),
            65536,
        );
        rt::check!(_cmp, V8_Fatal, c"builder.CommitReservedEntry(OperandSize::kQuad, Smi::FromInt(3)) == 65536u");
        for _ in 1..256i32 {
            ConstantArrayBuilder::DiscardReservedEntry(builder, operand_size::kByte);
        }
        for _ in 257..65536i32 {
            ConstantArrayBuilder::DiscardReservedEntry(builder, operand_size::kShort);
        }
        for _ in 65537..131072i32 {
            ConstantArrayBuilder::DiscardReservedEntry(builder, operand_size::kQuad);
        }
        AstValueFactory::Internalize_Isolate(
            &raw mut ast_factory,
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
        );
        let constant_array =
            DirectHandle_TrustedFixedArray::new_TrustedFixedArray(ConstantArrayBuilder::ToFixedArray_Isolate(
                builder,
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
            ));
        let constant_array_len = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*constant_array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let _cmp = CmpEQImpl_u32_u32(constant_array_len, 65537);
        rt::check!(_cmp, V8_Fatal, c"constant_array_len == 65537u");
        let mut count: i32 = 1;
        for i in 0..constant_array_len {
            let mut expected = DirectHandle_Object::new();
            if i == 0 || i == 256 || i == 65536 {
                expected = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                    Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                        as *mut FactoryBase_Factory,
                    count as f64,
                ));
                count = count.wrapping_add(1);
            } else {
                expected = DirectHandle_Object::new_TheHole(FactoryBase_Factory::the_hole_value(Isolate::factory(
                    internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                )
                    as *mut FactoryBase_Factory));
            }
            rt::check!(
                Object::SameValue(
                    TaggedArrayBase_bb52::get(
                        constant_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                        i
                    ),
                    expected.op_deref()
                ),
                V8_Fatal,
                c"Object::SameValue(constant_array->get(i), *expected)"
            );
        }
    }
}

pub static ConstantArrayBuilderTest_ReservationsAtAllScales_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantArrayBuilderTest_ReservationsAtAllScales_Test_test_info_() {
    *ConstantArrayBuilderTest_ReservationsAtAllScales_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0bbb);
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReservationsAtAllScales".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    320,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver_ConstantArrayBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                320,
            ),
            SuiteApiResolver_ConstantArrayBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                320,
            ),
            unique_ptr_0bbb::release({
                *t_4.p() = __Cr_make_unique_4f27_712_24f27();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTest_ReservationsAtAllScales_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilderTest::dtor(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test {
    pub base: ConstantArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test_vtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test),
    pub SetUp: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test),
    pub TearDown: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test),
    pub TestBody: unsafe fn(*mut ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test),
    pub Setup: unsafe fn(
        *mut ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test_vtable {
        destroy: ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test::dtor,
        delete: |p0| unsafe {
            ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConstantArrayBuilderTest::ctor(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k16BitCapacity {
            if i % 2 == 0 {
                let _cmp = CmpEQImpl_usize_usize(i, ConstantArrayBuilder::InsertDeferred(builder));
                rt::check!(_cmp, V8_Fatal, c"i == builder.InsertDeferred()");
            } else {
                ConstantArrayBuilder::Insert_Tagged_Smi(builder, Smi::FromInt(i as i32));
            }
            i = i.wrapping_add(1);
        }
        let _cmp = CmpEQImpl_usize_usize(ConstantArrayBuilder::size(builder), ConstantArrayBuilderTest::k16BitCapacity);
        rt::check!(_cmp, V8_Fatal, c"builder.size() == k16BitCapacity");
        // Check values before reserved entries are inserted.
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k16BitCapacity {
            if i % 2 == 0 {
                // Check reserved values are null.
                let empty = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(ConstantArrayBuilder::At_Isolate(
                    builder,
                    i,
                    internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                ));
                rt::check!(empty.is_null(), V8_Fatal, c"empty.is_null()");
            } else {
                let _cmp = CmpEQImpl_i32_i32(
                    Cast_Smi_Object_Tagged(
                        ConstantArrayBuilder::At_Isolate(
                            builder,
                            i,
                            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                        )
                        .ToHandleChecked()
                        .op_deref(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .value(),
                    i as i32,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"Cast<Smi>(*builder.At(i, isolate()).ToHandleChecked()).value() == static_cast<int>(i)"
                );
            }
            i = i.wrapping_add(1);
        }
        // Insert reserved entries.
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k16BitCapacity {
            ConstantArrayBuilder::SetDeferredAt(
                builder,
                i,
                Handle_Object::new_Smi(handle_Smi(
                    Smi::FromInt(i as i32),
                    internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                )),
            );
            i = i.wrapping_add(2);
        }
        // Check values after reserved entries are inserted.
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k16BitCapacity {
            let _cmp = CmpEQImpl_i32_i32(
                Cast_Smi_Object_Tagged(
                    ConstantArrayBuilder::At_Isolate(
                        builder,
                        i,
                        internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                    )
                    .ToHandleChecked()
                    .op_deref(),
                    SourceLocation::CurrentIfDebug(),
                )
                .value(),
                i as i32,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"Cast<Smi>(*builder.At(i, isolate()).ToHandleChecked()).value() == static_cast<int>(i)"
            );
            i = i.wrapping_add(1);
        }
    }
}

pub static ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test_test_info_() {
    *ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa7e);
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateEntriesWithFixedReservations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    366,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver_ConstantArrayBuilderTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver_ConstantArrayBuilderTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                366,
            ),
            unique_ptr_fa7e::release({
                *t_4.p() = make_unique_0dde();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilderTest::dtor(this as *mut ConstantArrayBuilderTest); }
}
