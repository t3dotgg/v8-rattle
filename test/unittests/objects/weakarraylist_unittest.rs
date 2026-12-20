// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/weakarraylist-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_58cb, unique_ptr_9895, unique_ptr_fe43};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::allocation_type;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_e3679;
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
use crate::src::objects::maybe_object::kClearedWeakValue;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{MakeWeak, Tagged_MaybeObject};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union_Smi_Weak_FixedArray};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTest_CastMaybeObjectToUnion_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTest_CastMaybeObjectToUnion_Test_vtable {
    pub destroy: unsafe fn(*mut WeakArrayListTest_CastMaybeObjectToUnion_Test),
    pub delete: unsafe fn(*mut WeakArrayListTest_CastMaybeObjectToUnion_Test),
    pub SetUp: unsafe fn(*mut WeakArrayListTest_CastMaybeObjectToUnion_Test),
    pub TearDown: unsafe fn(*mut WeakArrayListTest_CastMaybeObjectToUnion_Test),
    pub TestBody: unsafe fn(*mut WeakArrayListTest_CastMaybeObjectToUnion_Test),
    pub Setup: unsafe fn(*mut WeakArrayListTest_CastMaybeObjectToUnion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakArrayListTest_CastMaybeObjectToUnion_Test_VTABLE: rt::Const<(
    rt::VTable<WeakArrayListTest_CastMaybeObjectToUnion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakArrayListTest_CastMaybeObjectToUnion_Test_vtable {
        destroy: WeakArrayListTest_CastMaybeObjectToUnion_Test::dtor,
        delete: |p0| unsafe {
            WeakArrayListTest_CastMaybeObjectToUnion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakArrayListTest_CastMaybeObjectToUnion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakArrayListTest_CastMaybeObjectToUnion_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let weak = Tagged_MaybeObject::internal_new_T_674_249b7::<FixedArray>(MakeWeak::<FixedArray>(
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )) as *mut FactoryBase<Factory>)
            .internal_op_deref_const_a21ff(),
        ));
        let smi = Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::FromInt(1));
        let cleared = Tagged_MaybeObject::new_Tagged_ClearedWeakValue(kClearedWeakValue);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    internal_Cast_T_SourceLocation_520_e3679::<MaybeObject, Union_Smi_Weak_FixedArray>(
                        weak,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base
                    .IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        21,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Cast<Target>(weak).IsWeak()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    internal_Cast_T_SourceLocation_520_e3679::<MaybeObject, Union_Smi_Weak_FixedArray>(
                        smi,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base
                    .internal_IsSmi_const_be119(),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        22,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Cast<Target>(smi).IsSmi()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    internal_Cast_T_SourceLocation_520_e3679::<MaybeObject, Union_Smi_Weak_FixedArray>(
                        cleared,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base
                    .IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        23,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Cast<Target>(cleared).IsCleared()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WeakArrayListTest_CastMaybeObjectToUnion_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakArrayListTest_CastMaybeObjectToUnion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakArrayListTest_CastMaybeObjectToUnion_Test_test_info_() {
    *WeakArrayListTest_CastMaybeObjectToUnion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9895);
        string::ctor_0(t_1.p(), c"WeakArrayListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CastMaybeObjectToUnion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                14,
            ),
            unique_ptr_9895::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakArrayListTest_CastMaybeObjectToUnion_Test>>(
                    TestFactoryImpl::<WeakArrayListTest_CastMaybeObjectToUnion_Test>::internal_new_c6ee7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakArrayListTest_CastMaybeObjectToUnion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTest_Compact_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTest_Compact_Test_vtable {
    pub destroy: unsafe fn(*mut WeakArrayListTest_Compact_Test),
    pub delete: unsafe fn(*mut WeakArrayListTest_Compact_Test),
    pub SetUp: unsafe fn(*mut WeakArrayListTest_Compact_Test),
    pub TearDown: unsafe fn(*mut WeakArrayListTest_Compact_Test),
    pub TestBody: unsafe fn(*mut WeakArrayListTest_Compact_Test),
    pub Setup: unsafe fn(*mut WeakArrayListTest_Compact_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakArrayListTest_Compact_Test_VTABLE: rt::Const<(rt::VTable<WeakArrayListTest_Compact_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakArrayListTest_Compact_Test_vtable {
            destroy: WeakArrayListTest_Compact_Test::dtor,
            delete: |p0| unsafe {
                WeakArrayListTest_Compact_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WeakArrayListTest_Compact_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WeakArrayListTest_Compact_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let list = Factory::NewWeakArrayList(
            Isolate::factory(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            10,
            allocation_type::kYoung,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"list->length().value()".as_ptr(),
                c"0u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
                    list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                &0,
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
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        28,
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
                c"list->capacity().value()".as_ptr(),
                c"10u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::capacity(
                    list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                &10,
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
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let some_object =
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )) as *mut FactoryBase<Factory>)
            .internal_op_deref_const_a21ff();
        let weak_ref = Tagged_MaybeObject::internal_new_T_674_249b7::<FixedArray>(MakeWeak::<FixedArray>(some_object));
        let smi = Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::FromInt(0));
        let cleared_ref = Tagged_MaybeObject::new_Tagged_ClearedWeakValue(kClearedWeakValue);
        WeakArrayList::Set_Tagged_MaybeObject(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            0,
            weak_ref,
            UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::Set_Tagged_MaybeObject(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            1,
            smi,
            UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::Set_Tagged_MaybeObject(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            2,
            cleared_ref,
            UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::Set_Tagged_MaybeObject(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            3,
            cleared_ref,
            UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_length(list.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 5);
        WeakArrayList::Compact(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"list->length().value()".as_ptr(),
                c"3u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
                    list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                &3,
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
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        42,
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
                c"list->capacity().value()".as_ptr(),
                c"10u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::capacity(
                    list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                &10,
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
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WeakArrayListTest_Compact_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakArrayListTest_Compact_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakArrayListTest_Compact_Test_test_info_() {
    *WeakArrayListTest_Compact_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_58cb);
        string::ctor_0(t_1.p(), c"WeakArrayListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Compact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                26,
            ),
            unique_ptr_58cb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakArrayListTest_Compact_Test>>(TestFactoryImpl::<
                    WeakArrayListTest_Compact_Test,
                >::internal_new_696af(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakArrayListTest_Compact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTest_OutOfPlaceCompact_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTest_OutOfPlaceCompact_Test_vtable {
    pub destroy: unsafe fn(*mut WeakArrayListTest_OutOfPlaceCompact_Test),
    pub delete: unsafe fn(*mut WeakArrayListTest_OutOfPlaceCompact_Test),
    pub SetUp: unsafe fn(*mut WeakArrayListTest_OutOfPlaceCompact_Test),
    pub TearDown: unsafe fn(*mut WeakArrayListTest_OutOfPlaceCompact_Test),
    pub TestBody: unsafe fn(*mut WeakArrayListTest_OutOfPlaceCompact_Test),
    pub Setup: unsafe fn(*mut WeakArrayListTest_OutOfPlaceCompact_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakArrayListTest_OutOfPlaceCompact_Test_VTABLE: rt::Const<(
    rt::VTable<WeakArrayListTest_OutOfPlaceCompact_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakArrayListTest_OutOfPlaceCompact_Test_vtable {
        destroy: WeakArrayListTest_OutOfPlaceCompact_Test::dtor,
        delete: |p0| unsafe {
            WeakArrayListTest_OutOfPlaceCompact_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakArrayListTest_OutOfPlaceCompact_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakArrayListTest_OutOfPlaceCompact_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let list = Factory::NewWeakArrayList(
            Isolate::factory(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            20,
            allocation_type::kYoung,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"list->length().value()".as_ptr(),
                c"0u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
                    list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                &0,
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
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        48,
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
                c"list->capacity().value()".as_ptr(),
                c"20u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::capacity(
                    list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                &20,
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
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let some_object =
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )) as *mut FactoryBase<Factory>)
            .internal_op_deref_const_a21ff();
        let weak_ref = Tagged_MaybeObject::internal_new_T_674_249b7::<FixedArray>(MakeWeak::<FixedArray>(some_object));
        let smi = Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::FromInt(0));
        let cleared_ref = Tagged_MaybeObject::new_Tagged_ClearedWeakValue(kClearedWeakValue);
        WeakArrayList::Set_Tagged_MaybeObject(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            0,
            weak_ref,
            UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::Set_Tagged_MaybeObject(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            1,
            smi,
            UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::Set_Tagged_MaybeObject(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            2,
            cleared_ref,
            UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::Set_Tagged_MaybeObject(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            3,
            smi,
            UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::Set_Tagged_MaybeObject(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            4,
            cleared_ref,
            UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_length(list.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 6);
        let compacted = Factory::CompactWeakArrayList(
            Isolate::factory(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            list,
            4,
            allocation_type::kYoung,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"list->length().value()".as_ptr(),
                c"6u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
                    list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                &6,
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
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        64,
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
                c"compacted->length().value()".as_ptr(),
                c"4u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
                    compacted.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                &4,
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
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        65,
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
                c"compacted->capacity().value()".as_ptr(),
                c"4u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::capacity(
                    compacted.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                &4,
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
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WeakArrayListTest_OutOfPlaceCompact_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakArrayListTest_OutOfPlaceCompact_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakArrayListTest_OutOfPlaceCompact_Test_test_info_() {
    *WeakArrayListTest_OutOfPlaceCompact_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fe43);
            string::ctor_0(t_1.p(), c"WeakArrayListTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"OutOfPlaceCompact".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        46,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                    46,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                    46,
                ),
                unique_ptr_fe43::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakArrayListTest_OutOfPlaceCompact_Test>>(
                        TestFactoryImpl::<WeakArrayListTest_OutOfPlaceCompact_Test>::internal_new_d414e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WeakArrayListTest_OutOfPlaceCompact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
