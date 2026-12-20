// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jsobjects-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::base::logging::CmpEQImpl_i32_f64;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_JSAny, DirectHandle_Name, DirectHandle_Object, DirectHandle_String_};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_JSAny_Object_Handle, Cast_JSObject_JSAny_Tagged};
use crate::src::objects::heap_object::{IsJSArray, IsJSObject};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::Object;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_a3ed, make_unique_c298, make_unique_e2a2, unique_ptr_37ea, unique_ptr_c4da, unique_ptr_e407,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, SuiteApiResolver_TestWithContext,
};
use crate::test_::unittests::test_utils::{TestWithContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTest_ArgumentsMapped_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTest_ArgumentsMapped_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSObjectsTest_ArgumentsMapped_Test),
    pub delete: unsafe fn(*mut RunJSObjectsTest_ArgumentsMapped_Test),
    pub SetUp: unsafe fn(*mut RunJSObjectsTest_ArgumentsMapped_Test),
    pub TearDown: unsafe fn(*mut RunJSObjectsTest_ArgumentsMapped_Test),
    pub TestBody: unsafe fn(*mut RunJSObjectsTest_ArgumentsMapped_Test),
    pub Setup: unsafe fn(*mut RunJSObjectsTest_ArgumentsMapped_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSObjectsTest_ArgumentsMapped_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSObjectsTest_ArgumentsMapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSObjectsTest_ArgumentsMapped_Test_vtable {
        destroy: RunJSObjectsTest_ArgumentsMapped_Test::dtor,
        delete: |p0| unsafe {
            RunJSObjectsTest_ArgumentsMapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSObjectsTest_ArgumentsMapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSObjectsTest_ArgumentsMapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSObjectsTest_ArgumentsMapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a) { return arguments; })".as_ptr(),
            0,
        );
        let arguments = DirectHandle_JSAny::new_JSAny(Cast_JSAny_Object_Handle(
            FunctionTester::Call_Handle_Object_f92c(
                &raw mut T,
                FunctionTester::NewNumber(&raw mut T, 19.0),
                FunctionTester::NewNumber(&raw mut T, 23.0),
                FunctionTester::NewNumber(&raw mut T, 42.0),
                FunctionTester::NewNumber(&raw mut T, 65.0),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        rt::check!(
            IsJSObject(arguments.op_deref().base) && !IsJSArray(arguments.op_deref().base),
            V8_Fatal,
            c"IsJSObject(*arguments) && !IsJSArray(*arguments)"
        );
        rt::check!(
            JSObject::HasSloppyArgumentsElements(
                Cast_JSObject_JSAny_Tagged(arguments.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()
            ),
            V8_Fatal,
            c"Cast<JSObject>(*arguments)->HasSloppyArgumentsElements()"
        );
        let l = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::length_string(Isolate::factory(
            T.isolate,
        )
            as *mut FactoryBase_Factory));
        let length = DirectHandle_Object::new_Object(
            Object::GetProperty_Isolate_ptr(
                T.isolate,
                arguments,
                DirectHandle_Name::new_String__DirectHandle_String_(l),
            )
            .ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_i32_f64(4, Object::NumberValue_Tagged_Object(length.op_deref()));
        rt::check!(_cmp, V8_Fatal, c"4 == Object::NumberValue(*length)");
    }
}

pub static RunJSObjectsTest_ArgumentsMapped_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSObjectsTest_ArgumentsMapped_Test_test_info_() {
    *RunJSObjectsTest_ArgumentsMapped_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_37ea);
        string::ctor_0(t_1.p(), c"RunJSObjectsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArgumentsMapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                18,
            ),
            unique_ptr_37ea::release({
                *t_4.p() = make_unique_e2a2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSObjectsTest_ArgumentsMapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTest_ArgumentsUnmapped_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTest_ArgumentsUnmapped_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSObjectsTest_ArgumentsUnmapped_Test),
    pub delete: unsafe fn(*mut RunJSObjectsTest_ArgumentsUnmapped_Test),
    pub SetUp: unsafe fn(*mut RunJSObjectsTest_ArgumentsUnmapped_Test),
    pub TearDown: unsafe fn(*mut RunJSObjectsTest_ArgumentsUnmapped_Test),
    pub TestBody: unsafe fn(*mut RunJSObjectsTest_ArgumentsUnmapped_Test),
    pub Setup: unsafe fn(*mut RunJSObjectsTest_ArgumentsUnmapped_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSObjectsTest_ArgumentsUnmapped_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSObjectsTest_ArgumentsUnmapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSObjectsTest_ArgumentsUnmapped_Test_vtable {
        destroy: RunJSObjectsTest_ArgumentsUnmapped_Test::dtor,
        delete: |p0| unsafe {
            RunJSObjectsTest_ArgumentsUnmapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSObjectsTest_ArgumentsUnmapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSObjectsTest_ArgumentsUnmapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSObjectsTest_ArgumentsUnmapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a) { 'use strict'; return arguments; })".as_ptr(),
            0,
        );
        let arguments = DirectHandle_JSAny::new_JSAny(Cast_JSAny_Object_Handle(
            FunctionTester::Call_Handle_Object_f92c(
                &raw mut T,
                FunctionTester::NewNumber(&raw mut T, 19.0),
                FunctionTester::NewNumber(&raw mut T, 23.0),
                FunctionTester::NewNumber(&raw mut T, 42.0),
                FunctionTester::NewNumber(&raw mut T, 65.0),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        rt::check!(
            IsJSObject(arguments.op_deref().base) && !IsJSArray(arguments.op_deref().base),
            V8_Fatal,
            c"IsJSObject(*arguments) && !IsJSArray(*arguments)"
        );
        rt::check!(
            !JSObject::HasSloppyArgumentsElements(
                Cast_JSObject_JSAny_Tagged(arguments.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()
            ),
            V8_Fatal,
            c"!Cast<JSObject>(*arguments)->HasSloppyArgumentsElements()"
        );
        let l = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::length_string(Isolate::factory(
            T.isolate,
        )
            as *mut FactoryBase_Factory));
        let length = DirectHandle_Object::new_Object(
            Object::GetProperty_Isolate_ptr(
                T.isolate,
                arguments,
                DirectHandle_Name::new_String__DirectHandle_String_(l),
            )
            .ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_i32_f64(4, Object::NumberValue_Tagged_Object(length.op_deref()));
        rt::check!(_cmp, V8_Fatal, c"4 == Object::NumberValue(*length)");
    }
}

pub static RunJSObjectsTest_ArgumentsUnmapped_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSObjectsTest_ArgumentsUnmapped_Test_test_info_() {
    *RunJSObjectsTest_ArgumentsUnmapped_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c4da);
        string::ctor_0(t_1.p(), c"RunJSObjectsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArgumentsUnmapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                32,
            ),
            unique_ptr_c4da::release({
                *t_4.p() = make_unique_a3ed();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSObjectsTest_ArgumentsUnmapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTest_ArgumentsRest_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTest_ArgumentsRest_Test_vtable {
    pub destroy: unsafe fn(*mut RunJSObjectsTest_ArgumentsRest_Test),
    pub delete: unsafe fn(*mut RunJSObjectsTest_ArgumentsRest_Test),
    pub SetUp: unsafe fn(*mut RunJSObjectsTest_ArgumentsRest_Test),
    pub TearDown: unsafe fn(*mut RunJSObjectsTest_ArgumentsRest_Test),
    pub TestBody: unsafe fn(*mut RunJSObjectsTest_ArgumentsRest_Test),
    pub Setup: unsafe fn(*mut RunJSObjectsTest_ArgumentsRest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunJSObjectsTest_ArgumentsRest_Test_VTABLE: rt::Const<(
    rt::VTable<RunJSObjectsTest_ArgumentsRest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSObjectsTest_ArgumentsRest_Test_vtable {
        destroy: RunJSObjectsTest_ArgumentsRest_Test::dtor,
        delete: |p0| unsafe {
            RunJSObjectsTest_ArgumentsRest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunJSObjectsTest_ArgumentsRest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunJSObjectsTest_ArgumentsRest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunJSObjectsTest_ArgumentsRest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function(a, ...args) { return args; })".as_ptr(),
            0,
        );
        let arguments = DirectHandle_JSAny::new_JSAny(Cast_JSAny_Object_Handle(
            FunctionTester::Call_Handle_Object_f92c(
                &raw mut T,
                FunctionTester::NewNumber(&raw mut T, 19.0),
                FunctionTester::NewNumber(&raw mut T, 23.0),
                FunctionTester::NewNumber(&raw mut T, 42.0),
                FunctionTester::NewNumber(&raw mut T, 65.0),
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ));
        rt::check!(
            IsJSObject(arguments.op_deref().base) && IsJSArray(arguments.op_deref().base),
            V8_Fatal,
            c"IsJSObject(*arguments) && IsJSArray(*arguments)"
        );
        rt::check!(
            !JSObject::HasSloppyArgumentsElements(
                Cast_JSObject_JSAny_Tagged(arguments.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()
            ),
            V8_Fatal,
            c"!Cast<JSObject>(*arguments)->HasSloppyArgumentsElements()"
        );
        let l = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::length_string(Isolate::factory(
            T.isolate,
        )
            as *mut FactoryBase_Factory));
        let length = DirectHandle_Object::new_Object(
            Object::GetProperty_Isolate_ptr(
                T.isolate,
                arguments,
                DirectHandle_Name::new_String__DirectHandle_String_(l),
            )
            .ToHandleChecked(),
        );
        let _cmp = CmpEQImpl_i32_f64(3, Object::NumberValue_Tagged_Object(length.op_deref()));
        rt::check!(_cmp, V8_Fatal, c"3 == Object::NumberValue(*length)");
    }
}

pub static RunJSObjectsTest_ArgumentsRest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunJSObjectsTest_ArgumentsRest_Test_test_info_() {
    *RunJSObjectsTest_ArgumentsRest_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e407);
        string::ctor_0(t_1.p(), c"RunJSObjectsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArgumentsRest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                47,
            ),
            unique_ptr_e407::release({
                *t_4.p() = make_unique_c298();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSObjectsTest_ArgumentsRest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}
