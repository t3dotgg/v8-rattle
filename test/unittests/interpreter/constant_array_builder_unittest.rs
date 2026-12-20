// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/constant-array-builder-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_318b_1318b, make_unique_T_712, unique_ptr_0bbb, unique_ptr_30f9, unique_ptr_3ee2, unique_ptr_7843,
    unique_ptr_ac45, unique_ptr_bec5, unique_ptr_c2e5, unique_ptr_f01c, unique_ptr_f478, unique_ptr_fa7e,
};
use crate::lib::string::string;
use crate::opaque::HeapObjectSizeTag;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, CmpGEImpl_usize_usize, CmpLEImpl_usize_usize, CmpNEImpl_Tagged_Object_ref, V8_Fatal,
    base_CmpEQImpl_T_T_424_2e9a3, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::copies::base::logging::CmpEQImpl_usize_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle_Smi};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::interpreter::bytecode_operands::operand_size;
use crate::src::interpreter::constant_array_builder::ConstantArrayBuilder;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::{Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::fixed_array::{TaggedArrayBase_bb52, TrustedFixedArray};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::hole::TheHole;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::internal_Union_e13b5;
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ConstantArrayBuilderTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolateAndZone, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform,
    WithIsolateScopeMixin,
};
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
        TestWithIsolateAndZone::internal_ctor_19131(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const ConstantArrayBuilderTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithIsolateAndZone::internal_dtor_8de5d(this as *mut TestWithIsolateAndZone);
    }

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
        rt::local!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
        );
        let _ast_factory = rt::guard(ast_factory);
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k16BitCapacity {
            ConstantArrayBuilder::Insert(builder, i as f64 + 0.5);
            i = i.wrapping_add(1);
        }
        let _cmp = CmpEQImpl_usize_usize(ConstantArrayBuilder::size(builder), ConstantArrayBuilderTest::k16BitCapacity);
        rt::check!(_cmp, V8_Fatal, c"builder.size() == k16BitCapacity");
        AstValueFactory::Internalize_Isolate(
            ast_factory,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k16BitCapacity {
            let _cmp = CmpEQImpl_f64_f64(HeapNumber::value(internal_Cast_T_SourceLocation_520_d4b93::<Object, HeapNumber>(ConstantArrayBuilder::At_Isolate(builder, i, WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>)).ToHandleChecked(), SourceLocation::CurrentIfDebug()).internal_op_arrow_const_e867b().op_arrow()), i as f64 + 0.5);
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
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                35,
            ),
            __Cr_unique_ptr_318b_1318b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConstantArrayBuilderTest_AllocateAllEntries_Test>>(
                    TestFactoryImpl::<ConstantArrayBuilderTest_AllocateAllEntries_Test>::internal_new_9387f(),
                );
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
        rt::local!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        for i in 0..ConstantArrayBuilderTest_ToFixedArray_Test_TestBody_kNumberOfElements {
            ConstantArrayBuilder::Insert(builder, i as f64 + 0.5);
        }
        let constant_array =
            DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(ConstantArrayBuilder::ToFixedArray_Isolate(
                builder,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kNumberOfElements".as_ptr(),
                c"constant_array->length().value()".as_ptr(),
                ConstantArrayBuilderTest_ToFixedArray_Test_TestBody_kNumberOfElements_.p(),
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
                    constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TrustedFixedArrayBase,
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
            let actual = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_bb52::internal_get_u32_const_83419(
                    constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
                    i,
                ),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            );
            let expected = DirectHandle::<Object>::internal_new_T_674_f08ef(
                ConstantArrayBuilder::At_Isolate(
                    builder,
                    i as usize,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                )
                .ToHandleChecked(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_f64_f64(
                    &raw mut gtest_ar,
                    c"Object::NumberValue(*expected)".as_ptr(),
                    c"Object::NumberValue(*actual)".as_ptr(),
                    &Object::NumberValue_Tagged_Object(expected.internal_op_deref_const_1a7e3()),
                    &Object::NumberValue_Tagged_Object(actual.internal_op_deref_const_1a7e3()),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = Message::op_shl_u32(
                            Message::op_shl_i8_array_ref::<18>(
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
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                51,
            ),
            unique_ptr_bec5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConstantArrayBuilderTest_ToFixedArray_Test>>(
                    TestFactoryImpl::<ConstantArrayBuilderTest_ToFixedArray_Test>::internal_new_0bf30(),
                );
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
        rt::local!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        for i in 0..ConstantArrayBuilderTest_ToLargeFixedArray_Test_TestBody_kNumberOfElements {
            ConstantArrayBuilder::Insert(builder, i as f64 + 0.5);
        }
        let constant_array =
            DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(ConstantArrayBuilder::ToFixedArray_Isolate(
                builder,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kNumberOfElements".as_ptr(),
                c"constant_array->length().value()".as_ptr(),
                ConstantArrayBuilderTest_ToLargeFixedArray_Test_TestBody_kNumberOfElements_.p(),
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
                    constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TrustedFixedArrayBase,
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
            let actual = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_bb52::internal_get_u32_const_83419(
                    constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
                    i,
                ),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            );
            let expected = DirectHandle::<Object>::internal_new_T_674_f08ef(
                ConstantArrayBuilder::At_Isolate(
                    builder,
                    i as usize,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                )
                .ToHandleChecked(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_f64_f64(
                    &raw mut gtest_ar,
                    c"Object::NumberValue(*expected)".as_ptr(),
                    c"Object::NumberValue(*actual)".as_ptr(),
                    &Object::NumberValue_Tagged_Object(expected.internal_op_deref_const_1a7e3()),
                    &Object::NumberValue_Tagged_Object(actual.internal_op_deref_const_1a7e3()),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = Message::op_shl_u32(
                            Message::op_shl_i8_array_ref::<18>(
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
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                68,
            ),
            unique_ptr_3ee2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConstantArrayBuilderTest_ToLargeFixedArray_Test>>(
                    TestFactoryImpl::<ConstantArrayBuilderTest_ToLargeFixedArray_Test>::internal_new_ecd6b(),
                );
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
        rt::local!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
        );
        let _ast_factory = rt::guard(ast_factory);
        for i in 0..ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_TestBody_kNumberOfElements {
            ConstantArrayBuilder::CommitReservedEntry(
                builder,
                ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone),
                Smi::FromInt(i as i32),
            );
        }
        AstValueFactory::Internalize_Isolate(
            ast_factory,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        let constant_array =
            DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(ConstantArrayBuilder::ToFixedArray_Isolate(
                builder,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kNumberOfElements".as_ptr(),
                c"constant_array->length().value()".as_ptr(),
                ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test_TestBody_kNumberOfElements_.p(),
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
                    constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TrustedFixedArrayBase,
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
            let actual = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_bb52::internal_get_u32_const_83419(
                    constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
                    i,
                ),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            );
            let expected = DirectHandle::<Object>::internal_new_T_674_f08ef(
                ConstantArrayBuilder::At_Isolate(
                    builder,
                    i as usize,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                )
                .ToHandleChecked(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_f64_f64(
                    &raw mut gtest_ar,
                    c"Object::NumberValue(*expected)".as_ptr(),
                    c"Object::NumberValue(*actual)".as_ptr(),
                    &Object::NumberValue_Tagged_Object(expected.internal_op_deref_const_1a7e3()),
                    &Object::NumberValue_Tagged_Object(actual.internal_op_deref_const_1a7e3()),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = Message::op_shl_u32(
                            Message::op_shl_i8_array_ref::<18>(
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
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_7843::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test>,
                >(TestFactoryImpl::<
                    ConstantArrayBuilderTest_ToLargeFixedArrayWithReservations_Test,
                >::internal_new_4966a());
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
                rt::local!(builder, ConstantArrayBuilder);
                ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
                let _builder = rt::guard(builder);
                rt::local!(ast_factory, AstValueFactory);
                AstValueFactory::ctor(
                    ast_factory,
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    Isolate::ast_string_constants(WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    )),
                    HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    )),
                );
                let _ast_factory = rt::guard(ast_factory);
                for _ in 0..reserved {
                    let operand_size = ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone);
                    let _cmp = base_CmpEQImpl_T_T_424_2e9a3(operand_size, operand_size::kByte);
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
                // Commit reserved entries with duplicates and check size does not change.
                let duplicates_in_idx8_space =
                    reserved.min(ConstantArrayBuilderTest::k8BitCapacity.wrapping_sub(reserved));
                for i in 0..duplicates_in_idx8_space {
                    ConstantArrayBuilder::CommitReservedEntry(builder, operand_size::kByte, Smi::FromInt(i as i32));
                }
                // Now make reservations, and commit them with unique entries.
                for _ in 0..duplicates_in_idx8_space {
                    let operand_size = ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone);
                    let _cmp = base_CmpEQImpl_T_T_424_2e9a3(operand_size, operand_size::kByte);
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
                    ast_factory,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                );
                let constant_array = DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(
                    ConstantArrayBuilder::ToFixedArray_Isolate(
                        builder,
                        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        ),
                    ),
                );
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
                        constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TrustedFixedArrayBase,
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
                    let value = TaggedArrayBase_bb52::internal_get_u32_const_83419(
                        constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_bb52,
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
                let mut i = ConstantArrayBuilderTest::k8BitCapacity;
                while i < (2 * ConstantArrayBuilderTest::k8BitCapacity).wrapping_add(reserved) {
                    let value = TaggedArrayBase_bb52::internal_get_u32_const_83419(
                        constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_bb52,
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
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                105,
            ),
            unique_ptr_ac45::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test>,
                >(TestFactoryImpl::<
                    ConstantArrayBuilderTest_AllocateEntriesWithIdx8Reservations_Test,
                >::internal_new_79e50());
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
                rt::local!(builder, ConstantArrayBuilder);
                ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
                let _builder = rt::guard(builder);
                rt::local!(ast_factory, AstValueFactory);
                AstValueFactory::ctor(
                    ast_factory,
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    Isolate::ast_string_constants(WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    )),
                    HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    )),
                );
                let _ast_factory = rt::guard(ast_factory);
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
                    let _cmp = base_CmpEQImpl_T_T_424_2e9a3(operand_size, operand_size::kShort);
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
                    let _cmp = base_CmpEQImpl_T_T_424_2e9a3(operand_size, operand_size::kShort);
                    rt::check!(_cmp, V8_Fatal, c"operand_size == OperandSize::kShort");
                    ConstantArrayBuilder::CommitReservedEntry(builder, operand_size, Smi::FromInt(i as i32));
                    let _cmp = CmpEQImpl_usize_usize(
                        ConstantArrayBuilder::size(builder),
                        ConstantArrayBuilderTest::k8BitCapacity,
                    );
                    rt::check!(_cmp, V8_Fatal, c"builder.size() == k8BitCapacity");
                }
                let mut i = ConstantArrayBuilderTest::k8BitCapacity;
                while i < ConstantArrayBuilderTest::k8BitCapacity.wrapping_add(reserved) {
                    let operand_size = ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone);
                    let _cmp = base_CmpEQImpl_T_T_424_2e9a3(operand_size, operand_size::kShort);
                    rt::check!(_cmp, V8_Fatal, c"operand_size == OperandSize::kShort");
                    ConstantArrayBuilder::CommitReservedEntry(builder, operand_size, Smi::FromInt(i as i32));
                    let _cmp = CmpEQImpl_usize_usize(ConstantArrayBuilder::size(builder), i.wrapping_add(1));
                    rt::check!(_cmp, V8_Fatal, c"builder.size() == i + 1");
                    i = i.wrapping_add(1);
                }
                AstValueFactory::Internalize_Isolate(
                    ast_factory,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                );
                let constant_array = DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(
                    ConstantArrayBuilder::ToFixedArray_Isolate(
                        builder,
                        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        ),
                    ),
                );
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
                        constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TrustedFixedArrayBase,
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
                    let value = TaggedArrayBase_bb52::internal_get_u32_const_83419(
                        constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_bb52,
                        i as u32,
                    );
                    rt::check!(
                        Object::SameValue(
                            value,
                            FactoryBase::<Factory>::NewNumberFromSize_0(
                                Isolate::factory(WithInternalIsolateMixin::<
                                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                                    this as *const WithInternalIsolateMixin<
                                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                    >
                                )) as *mut FactoryBase<Factory>,
                                i
                            )
                            .internal_op_deref_const_8c205()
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
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    173,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                173,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                173,
            ),
            unique_ptr_30f9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test>,
                >(TestFactoryImpl::<
                    ConstantArrayBuilderTest_AllocateEntriesWithWideReservations_Test,
                >::internal_new_6dfff());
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
        rt::local!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
        );
        let _ast_factory = rt::guard(ast_factory);
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k8BitCapacity {
            let operand_size = ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone);
            let _cmp = base_CmpEQImpl_T_T_424_2e9a3(operand_size::kByte, operand_size);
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
            ast_factory,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        let constant_array =
            DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(ConstantArrayBuilder::ToFixedArray_Isolate(
                builder,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
                constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
            )),
            (2 * ConstantArrayBuilderTest::k8BitCapacity) as u32,
        );
        rt::check!(_cmp, V8_Fatal, c"constant_array->length().value() == static_cast<uint32_t>(2 * k8BitCapacity)");
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k8BitCapacity {
            let original = TaggedArrayBase_bb52::internal_get_u32_const_83419(
                constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
                ConstantArrayBuilderTest::k8BitCapacity.wrapping_add(i) as u32,
            );
            let duplicate = TaggedArrayBase_bb52::internal_get_u32_const_83419(
                constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
                i as u32,
            );
            rt::check!(Object::SameValue(original, duplicate), V8_Fatal, c"Object::SameValue(original, duplicate)");
            let reference =
                DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromSize_0(
                        Isolate::factory(WithInternalIsolateMixin::<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        )) as *mut FactoryBase<Factory>,
                        i,
                    ),
                );
            rt::check!(
                Object::SameValue(original, reference.internal_op_deref_const_1a7e3()),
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
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    220,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                220,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                220,
            ),
            unique_ptr_f478::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test>,
                >(TestFactoryImpl::<
                    ConstantArrayBuilderTest_GapFilledWhenLowReservationCommitted_Test,
                >::internal_new_a24d9());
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
        rt::local!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k8BitCapacity {
            let operand_size = ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone);
            let _cmp = base_CmpEQImpl_T_T_424_2e9a3(operand_size::kByte, operand_size);
            rt::check!(_cmp, V8_Fatal, c"OperandSize::kByte == operand_size");
            let _cmp = CmpEQImpl_usize_u32(ConstantArrayBuilder::size(builder), 0);
            rt::check!(_cmp, V8_Fatal, c"builder.size() == 0u");
            i = i.wrapping_add(1);
        }
        rt::local!(values, [f64; ConstantArrayBuilderTest::k8BitCapacity]);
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
            let reference =
                DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(
                        Isolate::factory(WithInternalIsolateMixin::<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        )) as *mut FactoryBase<Factory>,
                        i as f64 + 0.5,
                    ),
                );
            let original = DirectHandle::<Object>::internal_new_T_674_f08ef(
                ConstantArrayBuilder::At_Isolate(
                    builder,
                    ConstantArrayBuilderTest::k8BitCapacity.wrapping_add(i),
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                )
                .ToHandleChecked(),
            );
            rt::check!(
                Object::SameValue(original.internal_op_deref_const_1a7e3(), reference.internal_op_deref_const_1a7e3()),
                V8_Fatal,
                c"Object::SameValue(*original, *reference)"
            );
            let duplicate = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(ConstantArrayBuilder::At_Isolate(
                builder,
                i,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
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
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    254,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                254,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                254,
            ),
            unique_ptr_c2e5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test>,
                >(TestFactoryImpl::<
                    ConstantArrayBuilderTest_GapNotFilledWhenLowReservationDiscarded_Test,
                >::internal_new_1abe0());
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
        rt::local!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
        );
        let _ast_factory = rt::guard(ast_factory);
        let mut i: u32 = 0;
        while i < *ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_kNumberOfHoles.p() {
            let _cmp = base_CmpEQImpl_T_T_424_2e9a3(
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
        // The next value is pushed into the next slice.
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
            ast_factory,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        let constant_array =
            DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(ConstantArrayBuilder::ToFixedArray_Isolate(
                builder,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
                constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
            )),
            (*ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_k8BitCapacity.p()).wrapping_add(1),
        );
        rt::check!(_cmp, V8_Fatal, c"constant_array->length().value() == k8BitCapacity + 1");
        let mut i = *ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_kNumberOfHoles.p();
        while i < *ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_k8BitCapacity.p() {
            rt::check!(
                Object::SameValue(
                    TaggedArrayBase_bb52::internal_get_u32_const_83419(
                        constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_bb52,
                        i
                    ),
                    Tagged_Object::new_TaggedImpl_1_usize(
                        FactoryBase::<Factory>::internal_the_hole_value_53af7(
                            Isolate::factory(WithInternalIsolateMixin::<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                                this as *const WithInternalIsolateMixin<
                                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                >
                            )) as *mut FactoryBase<Factory>
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base
                    )
                ),
                V8_Fatal,
                c"Object::SameValue(constant_array->get(i), *isolate()->factory()->the_hole_value())"
            );
            i = i.wrapping_add(1);
        }
        let _cmp = CmpNEImpl_Tagged_Object_ref::<TheHole>(
            TaggedArrayBase_bb52::internal_get_u32_const_83419(
                constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
                (*ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_kNumberOfHoles.p())
                    .wrapping_sub(1),
            ),
            FactoryBase::<Factory>::internal_the_hole_value_53af7(Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )) as *mut FactoryBase<Factory>)
            .internal_op_deref_const_a21ff(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"constant_array->get(kNumberOfHoles - 1) != *isolate()->factory()->the_hole_value()"
        );
        let _cmp = CmpNEImpl_Tagged_Object_ref::<TheHole>(
            TaggedArrayBase_bb52::internal_get_u32_const_83419(
                constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
                *ConstantArrayBuilderTest_HolesWithUnusedReservations_Test_TestBody_k8BitCapacity.p(),
            ),
            FactoryBase::<Factory>::internal_the_hole_value_53af7(Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )) as *mut FactoryBase<Factory>)
            .internal_op_deref_const_a21ff(),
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
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    285,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                285,
            ),
            unique_ptr_f01c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConstantArrayBuilderTest_HolesWithUnusedReservations_Test>,
                >(TestFactoryImpl::<
                    ConstantArrayBuilderTest_HolesWithUnusedReservations_Test,
                >::internal_new_d6591());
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
        rt::local!(builder, ConstantArrayBuilder);
        ConstantArrayBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
        );
        let _ast_factory = rt::guard(ast_factory);
        for _ in 0..256i32 {
            let _cmp = base_CmpEQImpl_T_T_424_2e9a3(
                ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone),
                operand_size::kByte,
            );
            rt::check!(_cmp, V8_Fatal, c"builder.CreateReservedEntry() == OperandSize::kByte");
        }
        for _ in 256..65536i32 {
            let _cmp = base_CmpEQImpl_T_T_424_2e9a3(
                ConstantArrayBuilder::CreateReservedEntry(builder, operand_size::kNone),
                operand_size::kShort,
            );
            rt::check!(_cmp, V8_Fatal, c"builder.CreateReservedEntry() == OperandSize::kShort");
        }
        for _ in 65536..131072i32 {
            let _cmp = base_CmpEQImpl_T_T_424_2e9a3(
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
            ast_factory,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        let constant_array =
            DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(ConstantArrayBuilder::ToFixedArray_Isolate(
                builder,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
        let constant_array_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
                constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
            ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(constant_array_len, 65537);
        rt::check!(_cmp, V8_Fatal, c"constant_array_len == 65537u");
        let mut count: i32 = 1;
        for i in 0..constant_array_len {
            let expected: DirectHandle<Object>;
            if i == 0 || i == 256 || i == 65536 {
                expected = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(
                        Isolate::factory(WithInternalIsolateMixin::<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        )) as *mut FactoryBase<Factory>,
                        count as f64,
                    ),
                );
                count = count.wrapping_add(1);
            } else {
                expected =
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<TheHole>(
                        FactoryBase::<Factory>::internal_the_hole_value_53af7(
                            Isolate::factory(WithInternalIsolateMixin::<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                                this as *const WithInternalIsolateMixin<
                                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                >,
                            )) as *mut FactoryBase<Factory>,
                        ),
                    );
            }
            rt::check!(
                Object::SameValue(
                    TaggedArrayBase_bb52::internal_get_u32_const_83419(
                        constant_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_bb52,
                        i
                    ),
                    expected.internal_op_deref_const_1a7e3()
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
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    320,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                320,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                320,
            ),
            unique_ptr_0bbb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConstantArrayBuilderTest_ReservationsAtAllScales_Test>>(
                    TestFactoryImpl::<ConstantArrayBuilderTest_ReservationsAtAllScales_Test>::internal_new_ae775(),
                );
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
        rt::local!(builder, ConstantArrayBuilder);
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
                let empty = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(ConstantArrayBuilder::At_Isolate(
                    builder,
                    i,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                ));
                rt::check!(empty.is_null(), V8_Fatal, c"empty.is_null()");
            } else {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(Cast_Smi_Object_Tagged(ConstantArrayBuilder::At_Isolate(builder, i, WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>)).ToHandleChecked().internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()).value(), i as i32);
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
                Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(i as i32),
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                )),
            );
            i = i.wrapping_add(2);
        }
        // Check values after reserved entries are inserted.
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::k16BitCapacity {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                Cast_Smi_Object_Tagged(
                    ConstantArrayBuilder::At_Isolate(
                        builder,
                        i,
                        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        ),
                    )
                    .ToHandleChecked()
                    .internal_op_deref_const_2e33d(),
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
        string::ctor_0(t_1.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    366,
                );
                t_2.live()
            },
            GetTypeId_ConstantArrayBuilderTest(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                366,
            ),
            unique_ptr_fa7e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test>,
                >(TestFactoryImpl::<
                    ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test,
                >::internal_new_acd1e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTest_AllocateEntriesWithFixedReservations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilderTest::dtor(this as *mut ConstantArrayBuilderTest); }
}
