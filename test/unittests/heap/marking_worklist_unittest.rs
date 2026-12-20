// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/marking-worklist-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_82a1_b82a1, __Cr_unique_ptr_cb75_ccb75, make_unique_T_712, unique_ptr_1ec1, unique_ptr_488e,
    unique_ptr_7508, unique_ptr_78ec, unique_ptr_9418, unique_ptr_CppMarkingState,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::common::globals::PtrComprCageBase;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklists_Local};
use crate::src::objects::casting::Cast_HeapObject_Object_Tagged;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::roots::roots::{RootsTable, root_index};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_PushPop_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_PushPop_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTest_PushPop_Test),
    pub delete: unsafe fn(*mut MarkingWorklistTest_PushPop_Test),
    pub SetUp: unsafe fn(*mut MarkingWorklistTest_PushPop_Test),
    pub TearDown: unsafe fn(*mut MarkingWorklistTest_PushPop_Test),
    pub TestBody: unsafe fn(*mut MarkingWorklistTest_PushPop_Test),
    pub Setup: unsafe fn(*mut MarkingWorklistTest_PushPop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingWorklistTest_PushPop_Test_VTABLE: rt::Const<(rt::VTable<MarkingWorklistTest_PushPop_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkingWorklistTest_PushPop_Test_vtable {
            destroy: MarkingWorklistTest_PushPop_Test::dtor,
            delete: |p0| unsafe {
                MarkingWorklistTest_PushPop_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MarkingWorklistTest_PushPop_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MarkingWorklistTest_PushPop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MarkingWorklistTest_PushPop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, MarkingWorklists);
        MarkingWorklists::ctor(holder);
        let _holder = rt::guard(holder);
        rt::local!(worklists, MarkingWorklists_Local);
        MarkingWorklists_Local::ctor(
            worklists,
            holder,
            unique_ptr_CppMarkingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _worklists = rt::guard(worklists);
        let pushed_object = Cast_HeapObject_Object_Tagged(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                root_index::kFirstStrongRoot,
            )
            .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            SourceLocation::CurrentIfDebug(),
        );
        MarkingWorklists_Local::Push(worklists, pushed_object);
        let mut popped_object = Tagged_HeapObject::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_Local::Pop(
                    worklists,
                    &raw mut popped_object,
                )),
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
                            __data_: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        31,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.Pop(&popped_object)".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_227b(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingWorklistTest_PushPop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingWorklistTest_PushPop_Test_test_info_() {
    *MarkingWorklistTest_PushPop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7508);
        string::ctor_0(t_1.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PushPop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                21,
            ),
            unique_ptr_7508::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingWorklistTest_PushPop_Test>>(TestFactoryImpl::<
                    MarkingWorklistTest_PushPop_Test,
                >::internal_new_2ddce(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTest_PushPop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_PushPopOnHold_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_PushPopOnHold_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTest_PushPopOnHold_Test),
    pub delete: unsafe fn(*mut MarkingWorklistTest_PushPopOnHold_Test),
    pub SetUp: unsafe fn(*mut MarkingWorklistTest_PushPopOnHold_Test),
    pub TearDown: unsafe fn(*mut MarkingWorklistTest_PushPopOnHold_Test),
    pub TestBody: unsafe fn(*mut MarkingWorklistTest_PushPopOnHold_Test),
    pub Setup: unsafe fn(*mut MarkingWorklistTest_PushPopOnHold_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingWorklistTest_PushPopOnHold_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTest_PushPopOnHold_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingWorklistTest_PushPopOnHold_Test_vtable {
        destroy: MarkingWorklistTest_PushPopOnHold_Test::dtor,
        delete: |p0| unsafe {
            MarkingWorklistTest_PushPopOnHold_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingWorklistTest_PushPopOnHold_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingWorklistTest_PushPopOnHold_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MarkingWorklistTest_PushPopOnHold_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, MarkingWorklists);
        MarkingWorklists::ctor(holder);
        let _holder = rt::guard(holder);
        rt::local!(worklists, MarkingWorklists_Local);
        MarkingWorklists_Local::ctor(
            worklists,
            holder,
            unique_ptr_CppMarkingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _worklists = rt::guard(worklists);
        let pushed_object = Cast_HeapObject_Object_Tagged(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                root_index::kFirstStrongRoot,
            )
            .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            SourceLocation::CurrentIfDebug(),
        );
        MarkingWorklists_Local::PushOnHold(worklists, pushed_object);
        let mut popped_object = Tagged_HeapObject::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_Local::PopOnHold(
                    worklists,
                    &raw mut popped_object,
                )),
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
                            __data_: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.PopOnHold(&popped_object)".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_227b(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingWorklistTest_PushPopOnHold_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingWorklistTest_PushPopOnHold_Test_test_info_() {
    *MarkingWorklistTest_PushPopOnHold_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_488e);
            string::ctor_0(t_1.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"PushPopOnHold".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        35,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                    35,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                    35,
                ),
                unique_ptr_488e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingWorklistTest_PushPopOnHold_Test>>(
                        TestFactoryImpl::<MarkingWorklistTest_PushPopOnHold_Test>::internal_new_58c12(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MarkingWorklistTest_PushPopOnHold_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_MergeOnHold_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_MergeOnHold_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTest_MergeOnHold_Test),
    pub delete: unsafe fn(*mut MarkingWorklistTest_MergeOnHold_Test),
    pub SetUp: unsafe fn(*mut MarkingWorklistTest_MergeOnHold_Test),
    pub TearDown: unsafe fn(*mut MarkingWorklistTest_MergeOnHold_Test),
    pub TestBody: unsafe fn(*mut MarkingWorklistTest_MergeOnHold_Test),
    pub Setup: unsafe fn(*mut MarkingWorklistTest_MergeOnHold_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingWorklistTest_MergeOnHold_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTest_MergeOnHold_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingWorklistTest_MergeOnHold_Test_vtable {
        destroy: MarkingWorklistTest_MergeOnHold_Test::dtor,
        delete: |p0| unsafe {
            MarkingWorklistTest_MergeOnHold_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingWorklistTest_MergeOnHold_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingWorklistTest_MergeOnHold_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MarkingWorklistTest_MergeOnHold_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, MarkingWorklists);
        MarkingWorklists::ctor(holder);
        let _holder = rt::guard(holder);
        rt::local!(main_worklists, MarkingWorklists_Local);
        MarkingWorklists_Local::ctor(
            main_worklists,
            holder,
            unique_ptr_CppMarkingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _main_worklists = rt::guard(main_worklists);
        rt::local!(worker_worklists, MarkingWorklists_Local);
        MarkingWorklists_Local::ctor(
            worker_worklists,
            holder,
            unique_ptr_CppMarkingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _worker_worklists = rt::guard(worker_worklists);
        let pushed_object = Cast_HeapObject_Object_Tagged(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                root_index::kFirstStrongRoot,
            )
            .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            SourceLocation::CurrentIfDebug(),
        );
        MarkingWorklists_Local::PushOnHold(worker_worklists, pushed_object);
        MarkingWorklists_Local::Publish(worker_worklists);
        MarkingWorklists_Local::MergeOnHold(main_worklists);
        let mut popped_object = Tagged_HeapObject::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_Local::Pop(
                    main_worklists,
                    &raw mut popped_object,
                )),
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
                            __data_: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        62,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"main_worklists.Pop(&popped_object)".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_227b(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingWorklistTest_MergeOnHold_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingWorklistTest_MergeOnHold_Test_test_info_() {
    *MarkingWorklistTest_MergeOnHold_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cb75_ccb75);
        string::ctor_0(t_1.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeOnHold".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                49,
            ),
            __Cr_unique_ptr_cb75_ccb75::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MarkingWorklistTest_MergeOnHold_Test>>(TestFactoryImpl::<
                        MarkingWorklistTest_MergeOnHold_Test,
                    >::internal_new_7aea8(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTest_MergeOnHold_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test),
    pub delete: unsafe fn(*mut MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test),
    pub SetUp: unsafe fn(*mut MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test),
    pub TearDown: unsafe fn(*mut MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test),
    pub TestBody: unsafe fn(*mut MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test),
    pub Setup: unsafe fn(
        *mut MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test_vtable {
        destroy: MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test::dtor,
        delete: |p0| unsafe {
            MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, MarkingWorklists);
        MarkingWorklists::ctor(holder);
        let _holder = rt::guard(holder);
        rt::local!(main_worklists, MarkingWorklists_Local);
        MarkingWorklists_Local::ctor(
            main_worklists,
            holder,
            unique_ptr_CppMarkingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _main_worklists = rt::guard(main_worklists);
        rt::local!(worker_worklists, MarkingWorklists_Local);
        MarkingWorklists_Local::ctor(
            worker_worklists,
            holder,
            unique_ptr_CppMarkingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _worker_worklists = rt::guard(worker_worklists);
        let pushed_object = Cast_HeapObject_Object_Tagged(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                root_index::kFirstStrongRoot,
            )
            .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            SourceLocation::CurrentIfDebug(),
        );
        MarkingWorklists_Local::Push(main_worklists, pushed_object);
        MarkingWorklists_Local::ShareWork(main_worklists);
        let mut popped_object = Tagged_HeapObject::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_Local::Pop(
                    worker_worklists,
                    &raw mut popped_object,
                )),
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
                            __data_: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        78,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worker_worklists.Pop(&popped_object)".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_227b(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test_test_info_() {
    *MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_82a1_b82a1);
        string::ctor_0(t_1.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShareWorkIfGlobalPoolIsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                66,
            ),
            __Cr_unique_ptr_82a1_b82a1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test>>(
                    TestFactoryImpl::<MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test>::internal_new_cec45(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTest_ShareWorkIfGlobalPoolIsEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_ContextWorklistsPushPop_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_ContextWorklistsPushPop_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTest_ContextWorklistsPushPop_Test),
    pub delete: unsafe fn(*mut MarkingWorklistTest_ContextWorklistsPushPop_Test),
    pub SetUp: unsafe fn(*mut MarkingWorklistTest_ContextWorklistsPushPop_Test),
    pub TearDown: unsafe fn(*mut MarkingWorklistTest_ContextWorklistsPushPop_Test),
    pub TestBody: unsafe fn(*mut MarkingWorklistTest_ContextWorklistsPushPop_Test),
    pub Setup:
        unsafe fn(*mut MarkingWorklistTest_ContextWorklistsPushPop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingWorklistTest_ContextWorklistsPushPop_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTest_ContextWorklistsPushPop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingWorklistTest_ContextWorklistsPushPop_Test_vtable {
        destroy: MarkingWorklistTest_ContextWorklistsPushPop_Test::dtor,
        delete: |p0| unsafe {
            MarkingWorklistTest_ContextWorklistsPushPop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingWorklistTest_ContextWorklistsPushPop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingWorklistTest_ContextWorklistsPushPop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MarkingWorklistTest_ContextWorklistsPushPop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context: usize = 0xabcdef;
        rt::local!(holder, MarkingWorklists);
        MarkingWorklists::ctor(holder);
        let _holder = rt::guard(holder);
        {
            let mut t_2 = rt::room!([usize; 1]);
            rt::temp!(t_1, vector_ElementOfImplCorpusType);
            vector_ElementOfImplCorpusType::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<usize> {
                    __begin_: {
                        t_2 = [context];
                        &raw const t_2
                    } as *const usize,
                    __size_: 1,
                },
            );
            MarkingWorklists::CreateContextWorklists(holder, t_1.live());
        }
        rt::local!(worklists, MarkingWorklists_Local);
        MarkingWorklists_Local::ctor(
            worklists,
            holder,
            unique_ptr_CppMarkingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _worklists = rt::guard(worklists);
        let pushed_object = Cast_HeapObject_Object_Tagged(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                root_index::kFirstStrongRoot,
            )
            .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            SourceLocation::CurrentIfDebug(),
        );
        MarkingWorklists_Local::SwitchToContext(worklists, context);
        MarkingWorklists_Local::Push(worklists, pushed_object);
        MarkingWorklists_Local::SwitchToSharedForTesting(worklists);
        let mut popped_object = Tagged_HeapObject::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_Local::Pop(
                    worklists,
                    &raw mut popped_object,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.Pop(&popped_object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_227b(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        MarkingWorklists::ReleaseContextWorklists(holder);
    }
}

pub static MarkingWorklistTest_ContextWorklistsPushPop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingWorklistTest_ContextWorklistsPushPop_Test_test_info_() {
    *MarkingWorklistTest_ContextWorklistsPushPop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_78ec);
        string::ctor_0(t_1.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContextWorklistsPushPop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                82,
            ),
            unique_ptr_78ec::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingWorklistTest_ContextWorklistsPushPop_Test>>(
                    TestFactoryImpl::<MarkingWorklistTest_ContextWorklistsPushPop_Test>::internal_new_1eabc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTest_ContextWorklistsPushPop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_ContextWorklistsEmpty_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_ContextWorklistsEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTest_ContextWorklistsEmpty_Test),
    pub delete: unsafe fn(*mut MarkingWorklistTest_ContextWorklistsEmpty_Test),
    pub SetUp: unsafe fn(*mut MarkingWorklistTest_ContextWorklistsEmpty_Test),
    pub TearDown: unsafe fn(*mut MarkingWorklistTest_ContextWorklistsEmpty_Test),
    pub TestBody: unsafe fn(*mut MarkingWorklistTest_ContextWorklistsEmpty_Test),
    pub Setup:
        unsafe fn(*mut MarkingWorklistTest_ContextWorklistsEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingWorklistTest_ContextWorklistsEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTest_ContextWorklistsEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingWorklistTest_ContextWorklistsEmpty_Test_vtable {
        destroy: MarkingWorklistTest_ContextWorklistsEmpty_Test::dtor,
        delete: |p0| unsafe {
            MarkingWorklistTest_ContextWorklistsEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingWorklistTest_ContextWorklistsEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingWorklistTest_ContextWorklistsEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MarkingWorklistTest_ContextWorklistsEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context: usize = 0xabcdef;
        rt::local!(holder, MarkingWorklists);
        MarkingWorklists::ctor(holder);
        let _holder = rt::guard(holder);
        {
            let mut t_2 = rt::room!([usize; 1]);
            rt::temp!(t_1, vector_ElementOfImplCorpusType);
            vector_ElementOfImplCorpusType::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<usize> {
                    __begin_: {
                        t_2 = [context];
                        &raw const t_2
                    } as *const usize,
                    __size_: 1,
                },
            );
            MarkingWorklists::CreateContextWorklists(holder, t_1.live());
        }
        rt::local!(worklists, MarkingWorklists_Local);
        MarkingWorklists_Local::ctor(
            worklists,
            holder,
            unique_ptr_CppMarkingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _worklists = rt::guard(worklists);
        let pushed_object = Cast_HeapObject_Object_Tagged(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                root_index::kFirstStrongRoot,
            )
            .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            SourceLocation::CurrentIfDebug(),
        );
        MarkingWorklists_Local::SwitchToContext(worklists, context);
        MarkingWorklists_Local::Push(worklists, pushed_object);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_Local::IsEmpty(worklists)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        113,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        MarkingWorklists_Local::SwitchToSharedForTesting(worklists);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_Local::IsEmpty(worklists)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        115,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let mut popped_object = Tagged_HeapObject::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_Local::Pop(
                    worklists,
                    &raw mut popped_object,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.Pop(&popped_object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_227b(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_Local::IsEmpty(worklists)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, string);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        119,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklists.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        MarkingWorklists::ReleaseContextWorklists(holder);
    }
}

pub static MarkingWorklistTest_ContextWorklistsEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingWorklistTest_ContextWorklistsEmpty_Test_test_info_() {
    *MarkingWorklistTest_ContextWorklistsEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ec1);
        string::ctor_0(t_1.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContextWorklistsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_1ec1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingWorklistTest_ContextWorklistsEmpty_Test>>(
                    TestFactoryImpl::<MarkingWorklistTest_ContextWorklistsEmpty_Test>::internal_new_09123(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTest_ContextWorklistsEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_ContextWorklistCrossTask_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTest_ContextWorklistCrossTask_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTest_ContextWorklistCrossTask_Test),
    pub delete: unsafe fn(*mut MarkingWorklistTest_ContextWorklistCrossTask_Test),
    pub SetUp: unsafe fn(*mut MarkingWorklistTest_ContextWorklistCrossTask_Test),
    pub TearDown: unsafe fn(*mut MarkingWorklistTest_ContextWorklistCrossTask_Test),
    pub TestBody: unsafe fn(*mut MarkingWorklistTest_ContextWorklistCrossTask_Test),
    pub Setup:
        unsafe fn(*mut MarkingWorklistTest_ContextWorklistCrossTask_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingWorklistTest_ContextWorklistCrossTask_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTest_ContextWorklistCrossTask_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingWorklistTest_ContextWorklistCrossTask_Test_vtable {
        destroy: MarkingWorklistTest_ContextWorklistCrossTask_Test::dtor,
        delete: |p0| unsafe {
            MarkingWorklistTest_ContextWorklistCrossTask_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingWorklistTest_ContextWorklistCrossTask_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingWorklistTest_ContextWorklistCrossTask_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MarkingWorklistTest_ContextWorklistCrossTask_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context1: usize = 0x1abcdef;
        let context2: usize = 0x2abcdef;
        rt::local!(holder, MarkingWorklists);
        MarkingWorklists::ctor(holder);
        let _holder = rt::guard(holder);
        {
            let mut t_2 = rt::room!([usize; 2]);
            rt::temp!(t_1, vector_ElementOfImplCorpusType);
            vector_ElementOfImplCorpusType::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<usize> {
                    __begin_: {
                        t_2 = [context1, context2];
                        &raw const t_2
                    } as *const usize,
                    __size_: 2,
                },
            );
            MarkingWorklists::CreateContextWorklists(holder, t_1.live());
        }
        rt::local!(main_worklists, MarkingWorklists_Local);
        MarkingWorklists_Local::ctor(
            main_worklists,
            holder,
            unique_ptr_CppMarkingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _main_worklists = rt::guard(main_worklists);
        rt::local!(worker_worklists, MarkingWorklists_Local);
        MarkingWorklists_Local::ctor(
            worker_worklists,
            holder,
            unique_ptr_CppMarkingState::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _worker_worklists = rt::guard(worker_worklists);
        let pushed_object = Cast_HeapObject_Object_Tagged(
            RootsTable::slot(
                Isolate::roots_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                root_index::kFirstStrongRoot,
            )
            .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ))),
            SourceLocation::CurrentIfDebug(),
        );
        MarkingWorklists_Local::SwitchToContext(main_worklists, context1);
        MarkingWorklists_Local::Push(main_worklists, pushed_object);
        MarkingWorklists_Local::ShareWork(main_worklists);
        MarkingWorklists_Local::SwitchToContext(worker_worklists, context2);
        let mut popped_object = Tagged_HeapObject::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingWorklists_Local::Pop(
                    worker_worklists,
                    &raw mut popped_object,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worker_worklists.Pop(&popped_object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_227b(
                &raw mut gtest_ar,
                c"popped_object".as_ptr(),
                c"pushed_object".as_ptr(),
                &raw const popped_object,
                &raw const pushed_object,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"context1".as_ptr(),
                c"worker_worklists.Context()".as_ptr(),
                &raw const context1,
                &MarkingWorklists_Local::Context(worker_worklists),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        MarkingWorklists::ReleaseContextWorklists(holder);
    }
}

pub static MarkingWorklistTest_ContextWorklistCrossTask_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingWorklistTest_ContextWorklistCrossTask_Test_test_info_() {
    *MarkingWorklistTest_ContextWorklistCrossTask_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9418);
        string::ctor_0(t_1.p(), c"MarkingWorklistTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContextWorklistCrossTask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    123,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".as_ptr(),
                123,
            ),
            unique_ptr_9418::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingWorklistTest_ContextWorklistCrossTask_Test>>(
                    TestFactoryImpl::<MarkingWorklistTest_ContextWorklistCrossTask_Test>::internal_new_0bab4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingWorklistTest_ContextWorklistCrossTask_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
