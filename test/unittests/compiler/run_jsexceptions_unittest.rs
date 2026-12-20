// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jsexceptions-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5};
use crate::include::v8_message::Message;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_04f0_b04f0, __Cr_unique_ptr_0985_80985, __Cr_unique_ptr_b2a1_66c43bbe2b92b2a1,
    __Cr_unique_ptr_d94b_1d94b, make_unique_T_712, unique_ptr_1484, unique_ptr_1753, unique_ptr_3584, unique_ptr_4c5d,
    unique_ptr_5c71, unique_ptr_6aed, unique_ptr_6b55, unique_ptr_a3d3, unique_ptr_de0a, unique_ptr_e5aa,
};
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_Throw_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_Throw_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_Throw_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_Throw_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_Throw_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_Throw_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_Throw_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_Throw_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_Throw_Test_VTABLE: rt::Const<(rt::VTable<RunJSExceptionsTest_Throw_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSExceptionsTest_Throw_Test_vtable {
            destroy: RunJSExceptionsTest_Throw_Test::dtor,
            delete: |p0| unsafe {
                RunJSExceptionsTest_Throw_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSExceptionsTest_Throw_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSExceptionsTest_Throw_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_Throw_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"(function(a,b) { if (a) { throw b; } else { return b; }})".as_ptr(),
            0,
        );
        FunctionTester::CheckThrows_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"new Error".as_ptr(),
            )),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 23.0)),
        );
    }
}

pub static RunJSExceptionsTest_Throw_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_Throw_Test_test_info_() {
    *RunJSExceptionsTest_Throw_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b55);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Throw".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    15,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                15,
            ),
            unique_ptr_6b55::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_Throw_Test>>(TestFactoryImpl::<
                    RunJSExceptionsTest_Throw_Test,
                >::internal_new_35028(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_Throw_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_ThrowMessagePosition_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_ThrowMessagePosition_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_ThrowMessagePosition_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_ThrowMessagePosition_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_ThrowMessagePosition_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_ThrowMessagePosition_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_ThrowMessagePosition_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_ThrowMessagePosition_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_ThrowMessagePosition_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTest_ThrowMessagePosition_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTest_ThrowMessagePosition_Test_vtable {
        destroy: RunJSExceptionsTest_ThrowMessagePosition_Test::dtor,
        delete: |p0| unsafe {
            RunJSExceptionsTest_ThrowMessagePosition_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSExceptionsTest_ThrowMessagePosition_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSExceptionsTest_ThrowMessagePosition_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_ThrowMessagePosition_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            *RunJSExceptionsTest_ThrowMessagePosition_Test_TestBody_src.p(),
            0,
        );
        let context = Isolate::GetCurrentContext(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let mut message = FunctionTester::CheckThrowsReturnMessage_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            Message::GetLineNumber(Local::<Message>::op_arrow(&raw const message), context).FromMaybe(&-1),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == message->GetLineNumber(context).FromMaybe(-1)");
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(40, Message::GetStartPosition(Local::<Message>::op_arrow(&raw const message)));
        rt::check!(_cmp, V8_Fatal, c"40 == message->GetStartPosition()");
        message = FunctionTester::CheckThrowsReturnMessage_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            Message::GetLineNumber(Local::<Message>::op_arrow(&raw const message), context).FromMaybe(&-1),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == message->GetLineNumber(context).FromMaybe(-1)");
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(67, Message::GetStartPosition(Local::<Message>::op_arrow(&raw const message)));
        rt::check!(_cmp, V8_Fatal, c"67 == message->GetStartPosition()");
        message = FunctionTester::CheckThrowsReturnMessage_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 3.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::undefined(T)),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            Message::GetLineNumber(Local::<Message>::op_arrow(&raw const message), context).FromMaybe(&-1),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == message->GetLineNumber(context).FromMaybe(-1)");
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(95, Message::GetStartPosition(Local::<Message>::op_arrow(&raw const message)));
        rt::check!(_cmp, V8_Fatal, c"95 == message->GetStartPosition()");
    }
}

pub static RunJSExceptionsTest_ThrowMessagePosition_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_ThrowMessagePosition_Test_test_info_() {
    *RunJSExceptionsTest_ThrowMessagePosition_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e5aa);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThrowMessagePosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                23,
            ),
            unique_ptr_e5aa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_ThrowMessagePosition_Test>>(
                    TestFactoryImpl::<RunJSExceptionsTest_ThrowMessagePosition_Test>::internal_new_49355(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_ThrowMessagePosition_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static RunJSExceptionsTest_ThrowMessagePosition_Test_TestBody_src: rt::Global<*const i8> = rt::Global::new(c"(function(a, b) {        \n  if (a == 1) throw 1;   \n  if (a == 2) {throw 2}  \n  if (a == 3) {0;throw 3}\n  throw 4;               \n})                       ".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_ThrowMessageDirectly_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_ThrowMessageDirectly_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_ThrowMessageDirectly_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_ThrowMessageDirectly_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_ThrowMessageDirectly_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_ThrowMessageDirectly_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_ThrowMessageDirectly_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_ThrowMessageDirectly_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_ThrowMessageDirectly_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTest_ThrowMessageDirectly_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTest_ThrowMessageDirectly_Test_vtable {
        destroy: RunJSExceptionsTest_ThrowMessageDirectly_Test::dtor,
        delete: |p0| unsafe {
            RunJSExceptionsTest_ThrowMessageDirectly_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSExceptionsTest_ThrowMessageDirectly_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSExceptionsTest_ThrowMessageDirectly_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_ThrowMessageDirectly_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            *RunJSExceptionsTest_ThrowMessageDirectly_Test_TestBody_src.p(),
            0,
        );
        let context = Isolate::GetCurrentContext(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let t = v8_Just_T_148_b0ff5::<bool>(true);
        let mut message = FunctionTester::CheckThrowsReturnMessage_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"Wat?".as_ptr())),
        );
        rt::check!(
            Maybe::<bool>::op_eq_Maybe_bool_ref(
                &raw const t,
                &Value::Equals(
                    Local::<crate::include::v8_primitive::String_>::op_arrow(&Message::Get(Local::<Message>::op_arrow(
                        &raw const message
                    ))) as *const Value,
                    context,
                    Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"Uncaught Error: Wat?".as_ptr()
                    ))
                )
            ),
            V8_Fatal,
            c"t == message->Get()->Equals(context, NewString(\"Uncaught Error: Wat?\"))"
        );
        message = FunctionTester::CheckThrowsReturnMessage_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"Kaboom!".as_ptr(),
            )),
        );
        rt::check!(
            Maybe::<bool>::op_eq_Maybe_bool_ref(
                &raw const t,
                &Value::Equals(
                    Local::<crate::include::v8_primitive::String_>::op_arrow(&Message::Get(Local::<Message>::op_arrow(
                        &raw const message
                    ))) as *const Value,
                    context,
                    Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"Uncaught Kaboom!".as_ptr()
                    ))
                )
            ),
            V8_Fatal,
            c"t == message->Get()->Equals(context, NewString(\"Uncaught Kaboom!\"))"
        );
    }
}

pub static RunJSExceptionsTest_ThrowMessageDirectly_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_ThrowMessageDirectly_Test_test_info_() {
    *RunJSExceptionsTest_ThrowMessageDirectly_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c5d);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThrowMessageDirectly".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    48,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                48,
            ),
            unique_ptr_4c5d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_ThrowMessageDirectly_Test>>(
                    TestFactoryImpl::<RunJSExceptionsTest_ThrowMessageDirectly_Test>::internal_new_809e4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_ThrowMessageDirectly_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static RunJSExceptionsTest_ThrowMessageDirectly_Test_TestBody_src: rt::Global<*const i8> =
    rt::Global::new(c"(function(a, b) {  if (a) { throw b; } else { throw new Error(b); }})".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_ThrowMessageIndirectly_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_ThrowMessageIndirectly_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_ThrowMessageIndirectly_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_ThrowMessageIndirectly_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_ThrowMessageIndirectly_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_ThrowMessageIndirectly_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_ThrowMessageIndirectly_Test),
    pub Setup:
        unsafe fn(*mut RunJSExceptionsTest_ThrowMessageIndirectly_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_ThrowMessageIndirectly_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTest_ThrowMessageIndirectly_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTest_ThrowMessageIndirectly_Test_vtable {
        destroy: RunJSExceptionsTest_ThrowMessageIndirectly_Test::dtor,
        delete: |p0| unsafe {
            RunJSExceptionsTest_ThrowMessageIndirectly_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSExceptionsTest_ThrowMessageIndirectly_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSExceptionsTest_ThrowMessageIndirectly_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_ThrowMessageIndirectly_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            *RunJSExceptionsTest_ThrowMessageIndirectly_Test_TestBody_src.p(),
            0,
        );
        let context = Isolate::GetCurrentContext(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let t = v8_Just_T_148_b0ff5::<bool>(true);
        let mut message = FunctionTester::CheckThrowsReturnMessage_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"Wat?".as_ptr())),
        );
        rt::check!(
            Maybe::<bool>::op_eq_Maybe_bool_ref(
                &raw const t,
                &Value::Equals(
                    Local::<crate::include::v8_primitive::String_>::op_arrow(&Message::Get(Local::<Message>::op_arrow(
                        &raw const message
                    ))) as *const Value,
                    context,
                    Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"Uncaught Error: Wat?".as_ptr()
                    ))
                )
            ),
            V8_Fatal,
            c"t == message->Get()->Equals(context, NewString(\"Uncaught Error: Wat?\"))"
        );
        message = FunctionTester::CheckThrowsReturnMessage_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"Kaboom!".as_ptr(),
            )),
        );
        rt::check!(
            Maybe::<bool>::op_eq_Maybe_bool_ref(
                &raw const t,
                &Value::Equals(
                    Local::<crate::include::v8_primitive::String_>::op_arrow(&Message::Get(Local::<Message>::op_arrow(
                        &raw const message
                    ))) as *const Value,
                    context,
                    Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"Uncaught Kaboom!".as_ptr()
                    ))
                )
            ),
            V8_Fatal,
            c"t == message->Get()->Equals(context, NewString(\"Uncaught Kaboom!\"))"
        );
    }
}

pub static RunJSExceptionsTest_ThrowMessageIndirectly_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_ThrowMessageIndirectly_Test_test_info_() {
    *RunJSExceptionsTest_ThrowMessageIndirectly_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6aed);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThrowMessageIndirectly".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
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
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                66,
            ),
            unique_ptr_6aed::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_ThrowMessageIndirectly_Test>>(
                    TestFactoryImpl::<RunJSExceptionsTest_ThrowMessageIndirectly_Test>::internal_new_794ec(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_ThrowMessageIndirectly_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static RunJSExceptionsTest_ThrowMessageIndirectly_Test_TestBody_src: rt::Global<*const i8> = rt::Global::new(c"(function(a, b) {  try {    if (a) { throw b; } else { throw new Error(b); }  } finally {    try { throw 'clobber'; } catch (e) { 'unclobber'; }  }})".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_Catch_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_Catch_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_Catch_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_Catch_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_Catch_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_Catch_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_Catch_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_Catch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_Catch_Test_VTABLE: rt::Const<(rt::VTable<RunJSExceptionsTest_Catch_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSExceptionsTest_Catch_Test_vtable {
            destroy: RunJSExceptionsTest_Catch_Test::dtor,
            delete: |p0| unsafe {
                RunJSExceptionsTest_Catch_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSExceptionsTest_Catch_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSExceptionsTest_Catch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_Catch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  try {    r += 'A-';    throw 'B-';  } catch (e) {    r += e;  }  return r;})".as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::CheckCall(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-A-B-".as_ptr(),
            )),
        );
    }
}

pub static RunJSExceptionsTest_Catch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_Catch_Test_test_info_() {
    *RunJSExceptionsTest_Catch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a3d3);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Catch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                88,
            ),
            unique_ptr_a3d3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_Catch_Test>>(TestFactoryImpl::<
                    RunJSExceptionsTest_Catch_Test,
                >::internal_new_72844(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_Catch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_CatchNested_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_CatchNested_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_CatchNested_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_CatchNested_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_CatchNested_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_CatchNested_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_CatchNested_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_CatchNested_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_CatchNested_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTest_CatchNested_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTest_CatchNested_Test_vtable {
        destroy: RunJSExceptionsTest_CatchNested_Test::dtor,
        delete: |p0| unsafe {
            RunJSExceptionsTest_CatchNested_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSExceptionsTest_CatchNested_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSExceptionsTest_CatchNested_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_CatchNested_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  try {    r += 'A-';    throw 'C-';  } catch (e) {    try {      throw 'B-';    } catch (e) {      r += e;    }    r += e;  }  return r;})".as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::CheckCall(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-A-B-C-".as_ptr(),
            )),
        );
    }
}

pub static RunJSExceptionsTest_CatchNested_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_CatchNested_Test_test_info_() {
    *RunJSExceptionsTest_CatchNested_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_04f0_b04f0);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CatchNested".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                105,
            ),
            __Cr_unique_ptr_04f0_b04f0::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_CatchNested_Test>>(TestFactoryImpl::<
                        RunJSExceptionsTest_CatchNested_Test,
                    >::internal_new_b12d2(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_CatchNested_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_CatchBreak_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_CatchBreak_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_CatchBreak_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_CatchBreak_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_CatchBreak_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_CatchBreak_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_CatchBreak_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_CatchBreak_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_CatchBreak_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTest_CatchBreak_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTest_CatchBreak_Test_vtable {
        destroy: RunJSExceptionsTest_CatchBreak_Test::dtor,
        delete: |p0| unsafe {
            RunJSExceptionsTest_CatchBreak_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSExceptionsTest_CatchBreak_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSExceptionsTest_CatchBreak_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_CatchBreak_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  L: try {    r += 'A-';    if (a) break L;    r += 'B-';    throw 'C-';  } catch (e) {    if (b) break L;    r += e;  }  r += 'D-';  return r;})".as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-A-D-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-A-B-D-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-A-B-C-D-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
    }
}

pub static RunJSExceptionsTest_CatchBreak_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_CatchBreak_Test_test_info_() {
    *RunJSExceptionsTest_CatchBreak_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b2a1_66c43bbe2b92b2a1);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CatchBreak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                127,
            ),
            __Cr_unique_ptr_b2a1_66c43bbe2b92b2a1::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_CatchBreak_Test>>(TestFactoryImpl::<
                        RunJSExceptionsTest_CatchBreak_Test,
                    >::internal_new_d0624(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_CatchBreak_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_CatchCall_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_CatchCall_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_CatchCall_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_CatchCall_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_CatchCall_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_CatchCall_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_CatchCall_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_CatchCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_CatchCall_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTest_CatchCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTest_CatchCall_Test_vtable {
        destroy: RunJSExceptionsTest_CatchCall_Test::dtor,
        delete: |p0| unsafe {
            RunJSExceptionsTest_CatchCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSExceptionsTest_CatchCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSExceptionsTest_CatchCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_CatchCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 = c"(function(fun) {  var r = '-';  try {    r += 'A-';    return r + 'B-' + fun();  } catch (e) {    r += e;  }  return r;})".as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function thrower() { throw 'T-'; }".as_ptr(),
        );
        FunctionTester::CheckCall_DirectHandle_Object_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-A-T-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(FunctionTester::NewFunction(
                T,
                c"thrower".as_ptr(),
            )),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function returner() { return 'R-'; }".as_ptr(),
        );
        FunctionTester::CheckCall_DirectHandle_Object_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-A-B-R-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(FunctionTester::NewFunction(
                T,
                c"returner".as_ptr(),
            )),
        );
    }
}

pub static RunJSExceptionsTest_CatchCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_CatchCall_Test_test_info_() {
    *RunJSExceptionsTest_CatchCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1753);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CatchCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                150,
            ),
            unique_ptr_1753::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_CatchCall_Test>>(TestFactoryImpl::<
                    RunJSExceptionsTest_CatchCall_Test,
                >::internal_new_f8813(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_CatchCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_Finally_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_Finally_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_Finally_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_Finally_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_Finally_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_Finally_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_Finally_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_Finally_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_Finally_Test_VTABLE: rt::Const<(rt::VTable<RunJSExceptionsTest_Finally_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunJSExceptionsTest_Finally_Test_vtable {
            destroy: RunJSExceptionsTest_Finally_Test::dtor,
            delete: |p0| unsafe {
                RunJSExceptionsTest_Finally_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RunJSExceptionsTest_Finally_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunJSExceptionsTest_Finally_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_Finally_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 =
            c"(function(a,b) {  var r = '-';  try {    r += 'A-';  } finally {    r += 'B-';  }  return r;})".as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::CheckCall(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-A-B-".as_ptr(),
            )),
        );
    }
}

pub static RunJSExceptionsTest_Finally_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_Finally_Test_test_info_() {
    *RunJSExceptionsTest_Finally_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c71);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Finally".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    170,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                170,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                170,
            ),
            unique_ptr_5c71::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_Finally_Test>>(TestFactoryImpl::<
                    RunJSExceptionsTest_Finally_Test,
                >::internal_new_201b8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_Finally_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_FinallyBreak_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_FinallyBreak_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_FinallyBreak_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_FinallyBreak_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_FinallyBreak_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_FinallyBreak_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_FinallyBreak_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_FinallyBreak_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_FinallyBreak_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTest_FinallyBreak_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTest_FinallyBreak_Test_vtable {
        destroy: RunJSExceptionsTest_FinallyBreak_Test::dtor,
        delete: |p0| unsafe {
            RunJSExceptionsTest_FinallyBreak_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSExceptionsTest_FinallyBreak_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSExceptionsTest_FinallyBreak_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_FinallyBreak_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 = c"(function(a,b) {  var r = '-';  L: try {    r += 'A-';    if (a) return r;    r += 'B-';    if (b) break L;    r += 'C-';  } finally {    r += 'D-';  }  return r;})".as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(T, c"-A-".as_ptr())),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-A-B-D-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(T)),
        );
        FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(FunctionTester::NewString(
                T,
                c"-A-B-C-D-".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::false_value(T)),
        );
    }
}

pub static RunJSExceptionsTest_FinallyBreak_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_FinallyBreak_Test_test_info_() {
    *RunJSExceptionsTest_FinallyBreak_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0985_80985);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FinallyBreak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    186,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                186,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                186,
            ),
            __Cr_unique_ptr_0985_80985::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_FinallyBreak_Test>>(TestFactoryImpl::<
                        RunJSExceptionsTest_FinallyBreak_Test,
                    >::internal_new_3ae2e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_FinallyBreak_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_DeoptTry_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_DeoptTry_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_DeoptTry_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_DeoptTry_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_DeoptTry_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_DeoptTry_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_DeoptTry_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_DeoptTry_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_DeoptTry_Test_VTABLE: rt::Const<
    (rt::VTable<RunJSExceptionsTest_DeoptTry_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTest_DeoptTry_Test_vtable {
        destroy: RunJSExceptionsTest_DeoptTry_Test::dtor,
        delete: |p0| unsafe {
            RunJSExceptionsTest_DeoptTry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSExceptionsTest_DeoptTry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSExceptionsTest_DeoptTry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_DeoptTry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 =
            c"(function f(a) {  try {    %DeoptimizeFunction(f);    throw a;  } catch (e) {    return e + 1;  }})"
                .as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::CheckCall_DirectHandle_Object_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
        );
    }
}

pub static RunJSExceptionsTest_DeoptTry_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_DeoptTry_Test_test_info_() {
    *RunJSExceptionsTest_DeoptTry_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de0a);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptTry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                208,
            ),
            unique_ptr_de0a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_DeoptTry_Test>>(TestFactoryImpl::<
                    RunJSExceptionsTest_DeoptTry_Test,
                >::internal_new_51dac(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_DeoptTry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_DeoptCatch_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_DeoptCatch_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_DeoptCatch_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_DeoptCatch_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_DeoptCatch_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_DeoptCatch_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_DeoptCatch_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_DeoptCatch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_DeoptCatch_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTest_DeoptCatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTest_DeoptCatch_Test_vtable {
        destroy: RunJSExceptionsTest_DeoptCatch_Test::dtor,
        delete: |p0| unsafe {
            RunJSExceptionsTest_DeoptCatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSExceptionsTest_DeoptCatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSExceptionsTest_DeoptCatch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_DeoptCatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 =
            c"(function f(a) {  try {    throw a;  } catch (e) {    %DeoptimizeFunction(f);    return e + 1;  }})"
                .as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::CheckCall_DirectHandle_Object_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
        );
    }
}

pub static RunJSExceptionsTest_DeoptCatch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_DeoptCatch_Test_test_info_() {
    *RunJSExceptionsTest_DeoptCatch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1484);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptCatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    223,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                223,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                223,
            ),
            unique_ptr_1484::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_DeoptCatch_Test>>(TestFactoryImpl::<
                        RunJSExceptionsTest_DeoptCatch_Test,
                    >::internal_new_75516(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_DeoptCatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_DeoptFinallyReturn_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_DeoptFinallyReturn_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_DeoptFinallyReturn_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_DeoptFinallyReturn_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_DeoptFinallyReturn_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_DeoptFinallyReturn_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_DeoptFinallyReturn_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_DeoptFinallyReturn_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_DeoptFinallyReturn_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTest_DeoptFinallyReturn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTest_DeoptFinallyReturn_Test_vtable {
        destroy: RunJSExceptionsTest_DeoptFinallyReturn_Test::dtor,
        delete: |p0| unsafe {
            RunJSExceptionsTest_DeoptFinallyReturn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSExceptionsTest_DeoptFinallyReturn_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSExceptionsTest_DeoptFinallyReturn_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_DeoptFinallyReturn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 =
            c"(function f(a) {  try {    throw a;  } finally {    %DeoptimizeFunction(f);    return a + 1;  }})"
                .as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::CheckCall_DirectHandle_Object_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 2.0)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
        );
    }
}

pub static RunJSExceptionsTest_DeoptFinallyReturn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_DeoptFinallyReturn_Test_test_info_() {
    *RunJSExceptionsTest_DeoptFinallyReturn_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3584);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptFinallyReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    238,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                238,
            ),
            unique_ptr_3584::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_DeoptFinallyReturn_Test>>(
                    TestFactoryImpl::<RunJSExceptionsTest_DeoptFinallyReturn_Test>::internal_new_789a7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_DeoptFinallyReturn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_DeoptFinallyReThrow_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTest_DeoptFinallyReThrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTest_DeoptFinallyReThrow_Test),
    pub delete: unsafe fn(*mut RunJSExceptionsTest_DeoptFinallyReThrow_Test),
    pub SetUp: unsafe fn(*mut RunJSExceptionsTest_DeoptFinallyReThrow_Test),
    pub TearDown: unsafe fn(*mut RunJSExceptionsTest_DeoptFinallyReThrow_Test),
    pub TestBody: unsafe fn(*mut RunJSExceptionsTest_DeoptFinallyReThrow_Test),
    pub Setup: unsafe fn(*mut RunJSExceptionsTest_DeoptFinallyReThrow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSExceptionsTest_DeoptFinallyReThrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTest_DeoptFinallyReThrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSExceptionsTest_DeoptFinallyReThrow_Test_vtable {
        destroy: RunJSExceptionsTest_DeoptFinallyReThrow_Test::dtor,
        delete: |p0| unsafe {
            RunJSExceptionsTest_DeoptFinallyReThrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSExceptionsTest_DeoptFinallyReThrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSExceptionsTest_DeoptFinallyReThrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunJSExceptionsTest_DeoptFinallyReThrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let src: *const i8 =
            c"(function f(a) {  try {    throw a;  } finally {    %DeoptimizeFunction(f);  }})".as_ptr();
        rt::local!(T, FunctionTester);
        FunctionTester::ctor(
            T,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            src,
            0,
        );
        FunctionTester::CheckThrows_DirectHandle_Object(
            T,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(FunctionTester::NewObject(
                T,
                c"new Error".as_ptr(),
            )),
            DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::NewNumber(T, 1.0)),
        );
    }
}

pub static RunJSExceptionsTest_DeoptFinallyReThrow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSExceptionsTest_DeoptFinallyReThrow_Test_test_info_() {
    *RunJSExceptionsTest_DeoptFinallyReThrow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d94b_1d94b);
        string::ctor_0(t_1.p(), c"RunJSExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptFinallyReThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".as_ptr(),
                253,
            ),
            __Cr_unique_ptr_d94b_1d94b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunJSExceptionsTest_DeoptFinallyReThrow_Test>>(
                    TestFactoryImpl::<RunJSExceptionsTest_DeoptFinallyReThrow_Test>::internal_new_962ed(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSExceptionsTest_DeoptFinallyReThrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
