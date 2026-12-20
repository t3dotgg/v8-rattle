// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/array-list-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_7c15_c7c15, make_unique_T_712};
use crate::lib::string::string;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::allocation_type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_Smi};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::fixed_array::{ArrayList, TaggedArrayBase_ArrayList_Object_HeapObject, kDefaultMode};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayListTest_ArrayList_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayListTest_ArrayList_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayListTest_ArrayList_Test),
    pub delete: unsafe fn(*mut ArrayListTest_ArrayList_Test),
    pub SetUp: unsafe fn(*mut ArrayListTest_ArrayList_Test),
    pub TearDown: unsafe fn(*mut ArrayListTest_ArrayList_Test),
    pub TestBody: unsafe fn(*mut ArrayListTest_ArrayList_Test),
    pub Setup: unsafe fn(*mut ArrayListTest_ArrayList_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayListTest_ArrayList_Test_VTABLE: rt::Const<(rt::VTable<ArrayListTest_ArrayList_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArrayListTest_ArrayList_Test_vtable {
            destroy: ArrayListTest_ArrayList_Test::dtor,
            delete: |p0| unsafe {
                ArrayListTest_ArrayList_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ArrayListTest_ArrayList_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ArrayListTest_ArrayList_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const ArrayListTest_ArrayList_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let mut array = DirectHandle::<ArrayList>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_empty_array_list_96edf(Isolate::factory(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )) as *mut FactoryBase<Factory>),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"array->ulength().value()".as_ptr(),
                &0,
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        array = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            array,
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
                Smi::FromInt(100),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
            allocation_type::kYoung,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"array->ulength().value()".as_ptr(),
                &1,
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"100".as_ptr(),
                c"Smi::ToInt(array->get(0))".as_ptr(),
                &100,
                &Smi::ToInt(TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    0,
                )),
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
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        array = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_c2a0b(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            array,
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
                Smi::FromInt(200),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
                Smi::FromInt(300),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
            allocation_type::kYoung,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"array->ulength().value()".as_ptr(),
                &3,
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"100".as_ptr(),
                c"Smi::ToInt(array->get(0))".as_ptr(),
                &100,
                &Smi::ToInt(TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    0,
                )),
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
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"200".as_ptr(),
                c"Smi::ToInt(array->get(1))".as_ptr(),
                &200,
                &Smi::ToInt(TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    1,
                )),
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
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"300".as_ptr(),
                c"Smi::ToInt(array->get(2))".as_ptr(),
                &300,
                &Smi::ToInt(TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    2,
                )),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        TaggedArrayBase_ArrayList_Object_HeapObject::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_ecedf(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            2,
            Smi::FromInt(400),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"400".as_ptr(),
                c"Smi::ToInt(array->get(2))".as_ptr(),
                &400,
                &Smi::ToInt(TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    2,
                )),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        TaggedArrayBase_ArrayList_Object_HeapObject::internal_set_u32_Tagged_Object_WriteBarrierMode_3f38a(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_ArrayList_Object_HeapObject,
            2,
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))
                .undefined_value()
                .base
                .base
                .base,
            ),
            kDefaultMode,
        );
        ArrayList::set_length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"array->ulength().value()".as_ptr(),
                &2,
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"100".as_ptr(),
                c"Smi::ToInt(array->get(0))".as_ptr(),
                &100,
                &Smi::ToInt(TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    0,
                )),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"200".as_ptr(),
                c"Smi::ToInt(array->get(1))".as_ptr(),
                &200,
                &Smi::ToInt(TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    1,
                )),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
    }
}

pub static ArrayListTest_ArrayList_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ArrayListTest_ArrayList_Test_test_info_() {
    *ArrayListTest_ArrayList_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7c15_c7c15);
        string::ctor_0(t_1.p(), c"ArrayListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayList".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/array-list-unittest.cc".as_ptr(),
                17,
            ),
            __Cr_unique_ptr_7c15_c7c15::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ArrayListTest_ArrayList_Test>>(TestFactoryImpl::<
                    ArrayListTest_ArrayList_Test,
                >::internal_new_c77ba(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayListTest_ArrayList_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
