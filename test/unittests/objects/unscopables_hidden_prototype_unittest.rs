// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/unscopables-hidden-prototype-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_primitive::String_;
use crate::include::v8_template::{FunctionTemplate, Signature, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_a49b};
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_UnscopablesHiddenPrototypeTest;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnscopablesHiddenPrototypeTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnscopablesHiddenPrototypeTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn Cleanup(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"delete object.x;delete prototype.x;delete object[Symbol.unscopables];delete prototype[Symbol.unscopables];".as_ptr());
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
        let current_context =
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>);
        let t0 = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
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
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const t0),
                current_context,
            ))),
            current_context,
        ));
        let prototype = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local::<FunctionTemplate>::op_arrow(&raw const t1),
                current_context,
            ))),
            current_context,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetPrototype(
                Local::<Object>::op_arrow(&raw const object),
                current_context,
                Local::<Value>::new_T_373::<Object>(prototype)
            )),
            V8_Fatal,
            c"object->SetPrototype(current_context, prototype).FromJust()"
        );
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const current_context))),
            current_context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"object".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Object>(object),
        )
        .FromMaybe(&false);
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const current_context))),
            current_context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"prototype".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Object>(prototype),
        )
        .FromMaybe(&false);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"var result;var x = 0;object.x = 1;with (object) {  result = x;}result".as_ptr(),
                )),
                current_context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == RunJS(\"var result;\" \"var x = 0;\" \"object.x = 1;\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::Cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"var result;var x = 0;prototype.x = 2;with (object) {  result = x;}result".as_ptr(),
                )),
                current_context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == RunJS(\"var result;\" \"var x = 0;\" \"prototype.x = 2;\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::Cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"var result;var x = 0;object.x = 3;object[Symbol.unscopables] = {x: true};with (object) {  result = x;}result".as_ptr())), current_context)));
        rt::check!(_cmp, V8_Fatal, c"0 == RunJS(\"var result;\" \"var x = 0;\" \"object.x = 3;\" \"object[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::Cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"var result;var x = 0;prototype.x = 4;prototype[Symbol.unscopables] = {x: true};with (object) {  result = x;}result".as_ptr())), current_context)));
        rt::check!(_cmp, V8_Fatal, c"0 == RunJS(\"var result;\" \"var x = 0;\" \"prototype.x = 4;\" \"prototype[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::Cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"var result;var x = 0;object.x = 5;prototype[Symbol.unscopables] = {x: true};with (object) {  result = x;}result;".as_ptr())), current_context)));
        rt::check!(_cmp, V8_Fatal, c"0 == RunJS(\"var result;\" \"var x = 0;\" \"object.x = 5;\" \"prototype[Symbol.unscopables] = {x: true};\" \"with (object) {\" \"  result = x;\" \"}\" \"result;\") ->Int32Value(current_context) .FromJust()");
        UnscopablesHiddenPrototypeTest::Cleanup(this as *mut UnscopablesHiddenPrototypeTest);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"var result;var x = 0;prototype.x = 6;object[Symbol.unscopables] = {x: true};with (object) {  result = x;}result".as_ptr())), current_context)));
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
        string::ctor_0(t_1.p(), c"UnscopablesHiddenPrototypeTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            GetTypeId_UnscopablesHiddenPrototypeTest(),
            SuiteApiResolver::<UnscopablesHiddenPrototypeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/unscopables-hidden-prototype-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<UnscopablesHiddenPrototypeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/unscopables-hidden-prototype-unittest.cc".as_ptr(),
                25,
            ),
            unique_ptr_a49b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnscopablesHiddenPrototypeTest_Unscopables_Test>>(
                    TestFactoryImpl::<UnscopablesHiddenPrototypeTest_Unscopables_Test>::internal_new_0b5ca(),
                );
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
