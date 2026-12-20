// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/unscopables-hidden-prototype-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_Data, Local_Function, Local_FunctionTemplate, Local_Object, Local_Signature,
    Local_Value, MaybeLocal_Function, MaybeLocal_Object,
};
use crate::include::v8_maybe::{Maybe_bool, Maybe_i32};
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_template::{FunctionTemplate, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{make_unique_bb2a, unique_ptr_a49b};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_UnscopablesHiddenPrototypeTest, SuiteApiResolver_UnscopablesHiddenPrototypeTest,
};
use crate::test_::unittests::test_utils::{TestWithContext, WithIsolateMixin_TestWithPlatform, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnscopablesHiddenPrototypeTest {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnscopablesHiddenPrototypeTest_vtable {
    pub destroy: unsafe fn(*mut UnscopablesHiddenPrototypeTest),
    pub delete: unsafe fn(*mut UnscopablesHiddenPrototypeTest),
    pub SetUp: unsafe fn(*mut UnscopablesHiddenPrototypeTest),
    pub TearDown: unsafe fn(*mut UnscopablesHiddenPrototypeTest),
    pub TestBody: unsafe fn(*mut UnscopablesHiddenPrototypeTest),
    pub Setup: unsafe fn(*mut UnscopablesHiddenPrototypeTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnscopablesHiddenPrototypeTest_VTABLE: rt::Const<(rt::VTable<UnscopablesHiddenPrototypeTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnscopablesHiddenPrototypeTest_vtable {
            destroy: UnscopablesHiddenPrototypeTest::dtor,
            delete: |p0| unsafe {
                UnscopablesHiddenPrototypeTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl UnscopablesHiddenPrototypeTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const UnscopablesHiddenPrototypeTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }

    #[inline]
    pub unsafe fn Cleanup(this: *mut Self) {
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"delete object.x;delete prototype.x;delete object[Symbol.unscopables];delete prototype[Symbol.unscopables];".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnscopablesHiddenPrototypeTest_Unscopables_Test {
    pub base: UnscopablesHiddenPrototypeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnscopablesHiddenPrototypeTest_Unscopables_Test_vtable {
    pub destroy: unsafe fn(*mut UnscopablesHiddenPrototypeTest_Unscopables_Test),
    pub delete: unsafe fn(*mut UnscopablesHiddenPrototypeTest_Unscopables_Test),
    pub SetUp: unsafe fn(*mut UnscopablesHiddenPrototypeTest_Unscopables_Test),
    pub TearDown: unsafe fn(*mut UnscopablesHiddenPrototypeTest_Unscopables_Test),
    pub TestBody: unsafe fn(*mut UnscopablesHiddenPrototypeTest_Unscopables_Test),
    pub Setup:
        unsafe fn(*mut UnscopablesHiddenPrototypeTest_Unscopables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnscopablesHiddenPrototypeTest_Unscopables_Test_VTABLE: rt::Const<(
    rt::VTable<UnscopablesHiddenPrototypeTest_Unscopables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnscopablesHiddenPrototypeTest_Unscopables_Test_vtable {
        destroy: UnscopablesHiddenPrototypeTest_Unscopables_Test::dtor,
        delete: |p0| unsafe {
            UnscopablesHiddenPrototypeTest_Unscopables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnscopablesHiddenPrototypeTest_Unscopables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnscopablesHiddenPrototypeTest_Unscopables_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let current_context = TestWithContext::v8_context(this as *const TestWithContext);
        let t0 = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let t1 = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local_FunctionTemplate::op_arrow(&raw const t0),
                current_context,
            ))),
            current_context,
        ));
        let prototype = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local_FunctionTemplate::op_arrow(&raw const t1),
                current_context,
            ))),
            current_context,
        ));
        rt::check!(
            Maybe_bool::FromJust(&mut Object::SetPrototype(
                Local_Object::op_arrow(&raw const object),
                current_context,
                Local_Value::new_Object(prototype)
            )),
            V8_Fatal,
            c"object->SetPrototype(current_context, prototype).FromJust()"
        );
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const current_context))),
            current_context,
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"object".as_ptr(),
            )),
            Local_Value::new_Object(object),
        )
        .FromMaybe(&false);
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const current_context))),
            current_context,
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"prototype".as_ptr(),
            )),
            Local_Value::new_Object(prototype),
        )
        .FromMaybe(&false);
        let _cmp = CmpEQImpl_i32_i32(
            1,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&v8_TestWithIsolate::RunJS(
                    this as *mut v8_TestWithIsolate,
                    c"var result;var x = 0;object.x = 1;with (object) {  result = x;}result".as_ptr(),
                )),
                current_context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == RunJS(\"var result;\" \"var x = 0;\" \"object.x = 1;\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::Cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        let _cmp = CmpEQImpl_i32_i32(
            2,
            Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&v8_TestWithIsolate::RunJS(
                    this as *mut v8_TestWithIsolate,
                    c"var result;var x = 0;prototype.x = 2;with (object) {  result = x;}result".as_ptr(),
                )),
                current_context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == RunJS(\"var result;\" \"var x = 0;\" \"prototype.x = 2;\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::Cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        let _cmp = CmpEQImpl_i32_i32(0, Maybe_i32::FromJust(&mut Value::Int32Value(Local_Value::op_arrow(&v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var result;var x = 0;object.x = 3;object[Symbol.unscopables] = {x: true};with (object) {  result = x;}result".as_ptr())), current_context)));
        rt::check!(_cmp, V8_Fatal, c"0 == RunJS(\"var result;\" \"var x = 0;\" \"object.x = 3;\" \"object[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::Cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        let _cmp = CmpEQImpl_i32_i32(0, Maybe_i32::FromJust(&mut Value::Int32Value(Local_Value::op_arrow(&v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var result;var x = 0;prototype.x = 4;prototype[Symbol.unscopables] = {x: true};with (object) {  result = x;}result".as_ptr())), current_context)));
        rt::check!(_cmp, V8_Fatal, c"0 == RunJS(\"var result;\" \"var x = 0;\" \"prototype.x = 4;\" \"prototype[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::Cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        let _cmp = CmpEQImpl_i32_i32(0, Maybe_i32::FromJust(&mut Value::Int32Value(Local_Value::op_arrow(&v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var result;var x = 0;object.x = 5;prototype[Symbol.unscopables] = {x: true};with (object) {  result = x;}result;".as_ptr())), current_context)));
        rt::check!(_cmp, V8_Fatal, c"0 == RunJS(\"var result;\" \"var x = 0;\" \"object.x = 5;\" \"prototype[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result;\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::Cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        let _cmp = CmpEQImpl_i32_i32(0, Maybe_i32::FromJust(&mut Value::Int32Value(Local_Value::op_arrow(&v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var result;var x = 0;prototype.x = 6;object[Symbol.unscopables] = {x: true};with (object) {  result = x;}result".as_ptr())), current_context)));
        rt::check!(_cmp, V8_Fatal, c"0 == RunJS(\"var result;\" \"var x = 0;\" \"prototype.x = 6;\" \"object[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnscopablesHiddenPrototypeTest::ctor(this as *mut UnscopablesHiddenPrototypeTest);
        *(this as *mut *const rt::Table) =
            &raw const UnscopablesHiddenPrototypeTest_Unscopables_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnscopablesHiddenPrototypeTest_Unscopables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnscopablesHiddenPrototypeTest_Unscopables_Test_test_info_() {
    *UnscopablesHiddenPrototypeTest_Unscopables_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a49b);
        string::ctor_0(t_1.p(), c"UnscopablesHiddenPrototypeTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unscopables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/unscopables-hidden-prototype-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            GetTypeId_UnscopablesHiddenPrototypeTest(),
            SuiteApiResolver_UnscopablesHiddenPrototypeTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/unscopables-hidden-prototype-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver_UnscopablesHiddenPrototypeTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/unscopables-hidden-prototype-unittest.cc".as_ptr(),
                25,
            ),
            unique_ptr_a49b::release({
                *t_4.p() = make_unique_bb2a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnscopablesHiddenPrototypeTest_Unscopables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UnscopablesHiddenPrototypeTest::dtor(this as *mut UnscopablesHiddenPrototypeTest);
    }
}
