// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/interceptor-unittest.cc

use crate::include::v8_container::Array;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{
    FunctionCallbackInfo_Value, PropertyCallbackInfo_Array, PropertyCallbackInfo_Boolean, PropertyCallbackInfo_Integer,
    PropertyCallbackInfo_Value, ReturnValue_Integer, ReturnValue_Value,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Array, Local_Context, Local_Data, Local_Function, Local_FunctionTemplate, Local_Integer,
    Local_Name, Local_Object, Local_ObjectTemplate, Local_Signature, Local_Value, MaybeLocal_Array,
    MaybeLocal_Function, MaybeLocal_Object, MaybeLocal_String_, MaybeLocal_Value,
};
use crate::include::v8_object::{None_, Object, PropertyDescriptor, integrity_level, side_effect_type};
use crate::include::v8_primitive::{Boolean, Integer, Number, String_, Symbol, new_string_type};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{
    FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, NamedPropertyHandlerConfiguration,
    ObjectTemplate, Template, constructor_behavior, intercepted, kArrayProto_values, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::ios::{ios, ios_base};
use crate::lib::sstream::stringstream;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string};
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_3bd7d;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::src::flags::flags::v8_flags;
use crate::src::objects::casting::{Cast_JSInterceptorMap_Map_Tagged, Cast_JSObject_JSReceiver_DirectHandle};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::{IsJSInterceptorMap, Map};
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_b423_712_bb423, make_unique_49ea, make_unique_58e9, make_unique_6087, make_unique_6fde,
    make_unique_804b, make_unique_83ab, make_unique_8fad, make_unique_b01d, make_unique_ba95, make_unique_c639,
    make_unique_f40d, unique_ptr_271e, unique_ptr_3363, unique_ptr_5010, unique_ptr_5918, unique_ptr_82c8,
    unique_ptr_8794, unique_ptr_9b4f, unique_ptr_a379, unique_ptr_c1fd, unique_ptr_c25d, unique_ptr_c88c,
    unique_ptr_ffe5,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_InterceptorLoggingTest, GetTypeId_TestWithContext, SuiteApiResolver_InterceptorLoggingTest,
    SuiteApiResolver_TestWithContext,
};
use crate::test_::unittests::test_utils::{
    GetData_InterceptorData_a6fc, GetData_InterceptorData_ba6b, GetData_InterceptorData_e164, MakeData,
    TestWithContext, TestWithNativeContext, WithIsolateMixin_TestWithPlatform, v8_TestWithIsolate,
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
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn NamedGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
    NamedGetter(rt::same_bytes(p0), p1)
}

pub unsafe fn NamedGetter(property: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
    intercepted::kNo
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_FreezeApiObjectWithInterceptor_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_FreezeApiObjectWithInterceptor_Test_vtable {
    pub destroy: unsafe fn(*mut InterceptorTest_FreezeApiObjectWithInterceptor_Test),
    pub delete: unsafe fn(*mut InterceptorTest_FreezeApiObjectWithInterceptor_Test),
    pub SetUp: unsafe fn(*mut InterceptorTest_FreezeApiObjectWithInterceptor_Test),
    pub TearDown: unsafe fn(*mut InterceptorTest_FreezeApiObjectWithInterceptor_Test),
    pub TestBody: unsafe fn(*mut InterceptorTest_FreezeApiObjectWithInterceptor_Test),
    pub Setup:
        unsafe fn(*mut InterceptorTest_FreezeApiObjectWithInterceptor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorTest_FreezeApiObjectWithInterceptor_Test_VTABLE: rt::Const<(
    rt::VTable<InterceptorTest_FreezeApiObjectWithInterceptor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTest_FreezeApiObjectWithInterceptor_Test_vtable {
        destroy: InterceptorTest_FreezeApiObjectWithInterceptor_Test::dtor,
        delete: |p0| unsafe {
            InterceptorTest_FreezeApiObjectWithInterceptor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterceptorTest_FreezeApiObjectWithInterceptor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterceptorTest_FreezeApiObjectWithInterceptor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const InterceptorTest_FreezeApiObjectWithInterceptor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let tmpl = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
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
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const tmpl,
            ))),
            &NamedPropertyHandlerConfiguration::new(
                Some(NamedGetter_plain),
                None,
                None,
                None,
                None,
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
        );
        let ctor = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const tmpl),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let obj = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const ctor),
            TestWithContext::context(this as *const TestWithContext),
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::SetIntegrityLevel(
                        Local_Object::op_arrow(&raw const obj),
                        TestWithContext::context(this as *const TestWithContext),
                        integrity_level::kFrozen,
                    )
                    .IsNothing(),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        39,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"obj->SetIntegrityLevel(context(), IntegrityLevel::kFrozen).IsNothing()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(&raw const try_catch)),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        40,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
    }
}

pub static InterceptorTest_FreezeApiObjectWithInterceptor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InterceptorTest_FreezeApiObjectWithInterceptor_Test_test_info_() {
    *InterceptorTest_FreezeApiObjectWithInterceptor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8794);
        string::ctor_0(t_1.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FreezeApiObjectWithInterceptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    29,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                29,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                29,
            ),
            unique_ptr_8794::release({
                *t_4.p() = __Cr_make_unique_b423_712_bb423();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTest_FreezeApiObjectWithInterceptor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub unsafe fn NamedDescriptor_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
    NamedDescriptor(rt::same_bytes(p0), p1)
}

pub unsafe fn NamedDescriptor(property: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
    let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
    let mut names: [Local_Name; 4] = [
        Local_Name::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"enumerable".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
        Local_Name::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"configurable".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
        Local_Name::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"writable".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
        Local_Name::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"value".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
    ];
    let mut values: [Local_Value; 4] = [
        Local_Value::new_Boolean(Boolean::New(isolate, true)),
        Local_Value::new_Boolean(Boolean::New(isolate, true)),
        Local_Value::new_Boolean(Boolean::New(isolate, true)),
        Local_Value::new_Number(Number::New_i32(isolate, 42)),
    ];
    // The prototype must be an Object, so that `Object.prototype.get` can be
    // looked up.
    let descriptor = Object::New_Local_Value(
        isolate,
        Local_Value::new_Object(Object::New(isolate)),
        &raw mut names as *mut Local_Name,
        &raw mut values as *mut Local_Value,
        4,
    );
    ReturnValue_Value::Set_Object(&mut PropertyCallbackInfo_Value::GetReturnValue(info), descriptor);
    intercepted::kYes
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test_vtable {
    pub destroy: unsafe fn(*mut InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test),
    pub delete: unsafe fn(*mut InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test),
    pub SetUp: unsafe fn(*mut InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test),
    pub TearDown: unsafe fn(*mut InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test),
    pub TestBody: unsafe fn(*mut InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test),
    pub Setup: unsafe fn(
        *mut InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test_VTABLE: rt::Const<(
    rt::VTable<InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test_vtable {
        destroy: InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test::dtor,
        delete: |p0| unsafe {
            InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _try_catch = rt::guard(&raw mut try_catch);
        let tmpl = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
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
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const tmpl,
            ))),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandlerFla(
                None,
                None,
                Some(NamedDescriptor_plain),
                None,
                None,
                None,
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
        );
        let ctor = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const tmpl),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let obj = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const ctor),
            TestWithContext::context(this as *const TestWithContext),
        ));
        TestWithContext::SetGlobalProperty(this as *mut TestWithContext, c"obj".as_ptr(), Local_Value::new_Object(obj));
        v8_TestWithIsolate::TryRunJS(this as *mut v8_TestWithIsolate, c"Object.prototype.get = 3;obj.x = 4;".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(TryCatch::HasCaught(&raw const try_catch)),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        84,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }
}

pub static InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test_test_info_() {
    *InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_271e);
        string::ctor_0(t_1.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetPropertyDescriptorWithObjectPrototypeProps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                70,
            ),
            unique_ptr_271e::release({
                *t_4.p() = make_unique_8fad();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTest_GetPropertyDescriptorWithObjectPrototypeProps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorData {
    pub call_count: i32,
    pub items: vector_i32,
}

impl rt::Destroy for InterceptorData {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterceptorData) { InterceptorData::dtor(this) }
}

impl InterceptorData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).call_count = 0;
        vector_i32::ctor_initializer_list_i32(
            &raw mut (*this).items,
            initializer_list_i32 { __begin_: &[11i32, 22, 33] as *const [i32; 3] as *const i32, __size_: 3 },
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i32::dtor(&raw mut (*this).items); }
}

pub unsafe fn LengthGetter(info: *const FunctionCallbackInfo_Value) {
    let data = GetData_InterceptorData_a6fc(info);
    ReturnValue_Value::Set_u32(
        &mut FunctionCallbackInfo_Value::GetReturnValue(info),
        vector_i32::size(&raw const (*data).items) as u32,
    );
}

pub unsafe fn IndexedIterableToListCallback(info: *const PropertyCallbackInfo_Value) {
    let data = GetData_InterceptorData_ba6b(info);
    (*data).call_count = (*data).call_count.wrapping_add(1);
    let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    let length = vector_i32::size(&raw const (*data).items);
    let mut index: usize = 0;
    let array: Local_Array = {
        rt::large_temp!(t_1, __Cr_function_fn_3bd7d);
        __Cr_function_fn_3bd7d::ctor_Lambda_void(
            t_1.p(),
            IndexedIterableToListCallback_Lambda { isolate, data, index: &raw mut index },
        );
        MaybeLocal_Array::ToLocalChecked(&mut Array::New_Local_Context(context, length, t_1.live()))
    };
    ReturnValue_Value::Set_Array(&mut PropertyCallbackInfo_Value::GetReturnValue(info), array);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedIterableToListCallback_Lambda {
    pub isolate: *mut Isolate,
    pub data: *mut InterceptorData,
    pub index: *mut usize,
}

impl IndexedIterableToListCallback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> MaybeLocal_Value {
        if *(*this).index < vector_i32::size(&raw const (*(*this).data).items) {
            return MaybeLocal_Value::new_Integer(Integer::New(
                (*this).isolate,
                *vector_i32::op_index(&raw mut (*(*this).data).items, {
                    let v_1 = *(*this).index;
                    *(*this).index = v_1.wrapping_add(1);
                    v_1
                }),
            ));
        }
        MaybeLocal_Value::new()
    }
}

pub unsafe fn IndexedGetter(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
    let data = GetData_InterceptorData_ba6b(info);
    if (index as usize) < vector_i32::size(&raw const (*data).items) {
        ReturnValue_Value::Set_i32(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            *vector_i32::op_index(&raw mut (*data).items, index as usize),
        );
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn IndexedQuery(index: u32, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
    let data = GetData_InterceptorData_e164(info);
    if (index as usize) < vector_i32::size(&raw const (*data).items) {
        ReturnValue_Integer::Set(&mut PropertyCallbackInfo_Integer::GetReturnValue(info), None_ as i32);
        return intercepted::kYes;
    }
    intercepted::kNo
}

pub unsafe fn CreateIterableToListInterceptorTemplate(
    isolate: *mut Isolate,
    data: *mut InterceptorData,
    has_callback: bool,
) -> Local_FunctionTemplate {
    let tmpl = FunctionTemplate::New(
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
    let data_val = Local_Value::new_External(MakeData(isolate, data as *mut rt::c_void));
    ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
        Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
            &raw const tmpl,
        ))),
        &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyH(
            Some(IndexedGetter),
            None,
            Some(IndexedQuery),
            None,
            None,
            None,
            None,
            None,
            if has_callback { Some(IndexedIterableToListCallback) } else { None },
            Local_Data::new_Value(data_val),
            property_handler_flags::kNone,
        ),
    );
    let length_getter = FunctionTemplate::New(
        isolate,
        Some(LengthGetter),
        Local_Data::new_Value(data_val),
        Local_Signature::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    Template::Set(
        Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
            &raw const tmpl,
        ))) as *mut Template,
        Local_Name::new_String_(String_::NewFromUtf8Literal_4(
            isolate,
            c"foo".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        )),
        Local_Data::new_Integer(Integer::New(isolate, 42)),
        None_,
    );
    Template::SetAccessorProperty(
        Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
            &raw const tmpl,
        ))) as *mut Template,
        Local_Name::new_String_(String_::NewFromUtf8Literal_4(
            isolate,
            c"bar".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        )),
        length_getter,
        Local_FunctionTemplate::new(),
        None_,
    );
    Template::SetIntrinsicDataProperty(
        Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
            &raw const tmpl,
        ))) as *mut Template,
        Local_Name::new_Symbol(Symbol::GetIterator(isolate)),
        kArrayProto_values,
        None_,
    );
    Template::SetAccessorProperty(
        Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
            &raw const tmpl,
        ))) as *mut Template,
        Local_Name::new_String_(String_::NewFromUtf8Literal_7(
            isolate,
            c"length".as_ptr() as *const [i8; 7],
            new_string_type::kNormal,
        )),
        length_getter,
        Local_FunctionTemplate::new(),
        None_,
    );
    tmpl
}

pub unsafe fn CheckFastIterationResults(
    test: *mut TestWithContext,
    isolate: *mut Isolate,
    context: Local_Context,
    var_name: *const i8,
    data: *mut InterceptorData,
    expected_fast: bool,
) {
    let initial_count = (*data).call_count;
    let expected_length = vector_i32::size(&raw const (*data).items) as u32;
    let mut code_from = rt::room!(string);
    {
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                string::ctor_0(t_2.p(), c"Array.from(".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            },
            var_name,
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut code_from, t_1.live(), c")".as_ptr());
    }
    let _code_from = rt::guard(&raw mut code_from);
    let res_from = v8_TestWithIsolate::RunJS(test as *mut v8_TestWithIsolate, string::c_str(&raw const code_from));
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(Value::IsArray(Local_Value::op_arrow(&raw const res_from))),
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
                    TestPartResult::kFatalFailure,
                    string_view { __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(), __size_: 48 },
                    173,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_6.p(),
                            &raw const gtest_are_.assertion_result,
                            c"res_from->IsArray()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_6.live()
                    }),
                );
                AssertHelper::op_assign(t_5.live(), a_4);
            }
            return;
        }
    }
    let arr_from: Local_Array = res_from.As_Array();
    let mut code_spread = rt::room!(string);
    {
        rt::temp!(t_8, string);
        rt::temp!(t_7, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_7.p(),
            {
                string::ctor_0(t_8.p(), c"((...args) => args)(...".as_ptr(), rt::zeroed!(allocator_i8));
                t_8.live()
            },
            var_name,
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut code_spread, t_7.live(), c")".as_ptr());
    }
    let _code_spread = rt::guard(&raw mut code_spread);
    let res_spread = v8_TestWithIsolate::RunJS(test as *mut v8_TestWithIsolate, string::c_str(&raw const code_spread));
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(Value::IsArray(Local_Value::op_arrow(&raw const res_spread))),
            expected_result: true,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, string);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kFatalFailure,
                    string_view { __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(), __size_: 48 },
                    179,
                    string::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"res_spread->IsArray()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
            return;
        }
    }
    let arr_spread: Local_Array = res_spread.As_Array();
    if expected_fast {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"initial_count + 2".as_ptr(),
                c"data->call_count".as_ptr(),
                &initial_count.wrapping_add(2),
                &raw const (*data).call_count,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
    } else {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"initial_count".as_ptr(),
                c"data->call_count".as_ptr(),
                &raw const initial_count,
                &raw const (*data).call_count,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_u32(
            &raw mut gtest_ar,
            c"expected_length".as_ptr(),
            c"arr_from->Length()".as_ptr(),
            &raw const expected_length,
            &Array::Length(Local_Array::op_arrow(&raw const arr_from)),
        );
        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_19, Message);
                rt::temp!(t_21, AssertHelper);
                Message::ctor(t_19.p());
                let a_20 = t_19.live() as *const Message;
                AssertHelper::ctor(
                    t_21.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                    188,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_21.live(), a_20);
            }
            return;
        }
    }
    for i in 0..expected_length {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"data->items[i]".as_ptr(),
                c"arr_from->Get(context, i).ToLocalChecked().As<Integer>()->Value()".as_ptr(),
                vector_i32::op_index(&raw mut (*data).items, i as usize),
                &Integer::Value(Local_Integer::op_arrow(
                    &MaybeLocal_Value::ToLocalChecked(&mut Object::Get(
                        Local_Array::op_arrow(&raw const arr_from) as *mut Object,
                        context,
                        i,
                    ))
                    .As_Integer(),
                )),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_u32(
            &raw mut gtest_ar,
            c"expected_length".as_ptr(),
            c"arr_spread->Length()".as_ptr(),
            &raw const expected_length,
            &Array::Length(Local_Array::op_arrow(&raw const arr_spread)),
        );
        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_25, Message);
                rt::temp!(t_27, AssertHelper);
                Message::ctor(t_25.p());
                let a_26 = t_25.live() as *const Message;
                AssertHelper::ctor(
                    t_27.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                    195,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_27.live(), a_26);
            }
            return;
        }
    }
    for i in 0..expected_length {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"data->items[i]".as_ptr(),
                c"arr_spread->Get(context, i).ToLocalChecked().As<Integer>()->Value()".as_ptr(),
                vector_i32::op_index(&raw mut (*data).items, i as usize),
                &Integer::Value(Local_Integer::op_arrow(
                    &MaybeLocal_Value::ToLocalChecked(&mut Object::Get(
                        Local_Array::op_arrow(&raw const arr_spread) as *mut Object,
                        context,
                        i,
                    ))
                    .As_Integer(),
                )),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
                return;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test_vtable {
    pub destroy: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test),
    pub delete: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test),
    pub SetUp: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test),
    pub TearDown: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test),
    pub TestBody: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test),
    pub Setup: unsafe fn(
        *mut InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test_VTABLE: rt::Const<(
    rt::VTable<InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test_vtable {
        destroy: InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test::dtor,
        delete: |p0| unsafe {
            InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut enable_flag = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut enable_flag, &raw mut (*v8_flags.p()).fast_api_iterable_to_list, true);
        let _enable_flag = rt::guard(&raw mut enable_flag);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut data = rt::room!(InterceptorData);
        InterceptorData::ctor(&raw mut data);
        let _data = rt::guard(&raw mut data);
        let tmpl = CreateIterableToListInterceptorTemplate(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut data,
            true,
        );
        let ctor = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const tmpl),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let obj = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const ctor),
            TestWithContext::context(this as *const TestWithContext),
        ));
        TestWithContext::SetGlobalProperty(this as *mut TestWithContext, c"obj".as_ptr(), Local_Value::new_Object(obj));
        // Enabled flag state: callback called for Array.from and spread.
        CheckFastIterationResults(
            this as *mut TestWithContext,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            TestWithContext::context(this as *const TestWithContext),
            c"obj".as_ptr(),
            &raw mut data,
            true,
        );
    }
}

pub static InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test_test_info_() {
    *InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b4f);
        string::ctor_0(t_1.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IndexedInterceptorIterableToList_EnabledFlag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_9b4f::release({
                *t_4.p() = make_unique_f40d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTest_IndexedInterceptorIterableToList_EnabledFlag_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test_vtable {
    pub destroy: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test),
    pub delete: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test),
    pub SetUp: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test),
    pub TearDown: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test),
    pub TestBody: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test),
    pub Setup: unsafe fn(
        *mut InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test_VTABLE: rt::Const<(
    rt::VTable<InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test_vtable {
        destroy: InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test::dtor,
        delete: |p0| unsafe {
            InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut disable_flag = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut disable_flag, &raw mut (*v8_flags.p()).fast_api_iterable_to_list, false);
        let _disable_flag = rt::guard(&raw mut disable_flag);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut data = rt::room!(InterceptorData);
        InterceptorData::ctor(&raw mut data);
        let _data = rt::guard(&raw mut data);
        let tmpl = CreateIterableToListInterceptorTemplate(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut data,
            true,
        );
        let ctor = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const tmpl),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let obj = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const ctor),
            TestWithContext::context(this as *const TestWithContext),
        ));
        TestWithContext::SetGlobalProperty(this as *mut TestWithContext, c"obj".as_ptr(), Local_Value::new_Object(obj));
        // Disabled flag state: callback not called.
        CheckFastIterationResults(
            this as *mut TestWithContext,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            TestWithContext::context(this as *const TestWithContext),
            c"obj".as_ptr(),
            &raw mut data,
            false,
        );
    }
}

pub static InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test_test_info_() {
    *InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ffe5);
        string::ctor_0(t_1.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IndexedInterceptorIterableToList_DisabledFlag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    220,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                220,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                220,
            ),
            unique_ptr_ffe5::release({
                *t_4.p() = make_unique_804b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTest_IndexedInterceptorIterableToList_DisabledFlag_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test_vtable {
    pub destroy: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test),
    pub delete: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test),
    pub SetUp: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test),
    pub TearDown: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test),
    pub TestBody: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test),
    pub Setup: unsafe fn(
        *mut InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test_VTABLE: rt::Const<(
    rt::VTable<InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test_vtable {
        destroy: InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test::dtor,
        delete: |p0| unsafe {
            InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut enable_flag = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut enable_flag, &raw mut (*v8_flags.p()).fast_api_iterable_to_list, true);
        let _enable_flag = rt::guard(&raw mut enable_flag);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut data = rt::room!(InterceptorData);
        InterceptorData::ctor(&raw mut data);
        let _data = rt::guard(&raw mut data);
        let tmpl = CreateIterableToListInterceptorTemplate(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut data,
            true,
        );
        let ctor = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const tmpl),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let obj = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const ctor),
            TestWithContext::context(this as *const TestWithContext),
        ));
        TestWithContext::SetGlobalProperty(this as *mut TestWithContext, c"obj".as_ptr(), Local_Value::new_Object(obj));
        // Fresh state: callback called for Array.from and spread.
        CheckFastIterationResults(
            this as *mut TestWithContext,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            TestWithContext::context(this as *const TestWithContext),
            c"obj".as_ptr(),
            &raw mut data,
            true,
        );
        // Invalidate: add an own property to receiver.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"obj.foo = 'bar';".as_ptr());
        // Invalidated state: callback not called.
        CheckFastIterationResults(
            this as *mut TestWithContext,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            TestWithContext::context(this as *const TestWithContext),
            c"obj".as_ptr(),
            &raw mut data,
            false,
        );
        let i_obj = Cast_JSObject_JSReceiver_DirectHandle(
            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj), false),
            SourceLocation::CurrentIfDebug(),
        );
        let map = HeapObject::map(&raw const (*i_obj.op_arrow().op_arrow().op_arrow()).base.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsJSInterceptorMap(map)),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        260,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::IsJSInterceptorMap(map)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(JSInterceptorMap::supports_fast_iterable_to_list(
                    Cast_JSInterceptorMap_Map_Tagged(map, SourceLocation::CurrentIfDebug()).op_arrow(),
                )),
                expected_result: false,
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        262,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::Cast<i::JSInterceptorMap>(map)->supports_fast_iterable_to_list()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
    }
}

pub static InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test_test_info_() {
    *InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5918);
        string::ctor_0(t_1.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IndexedInterceptorIterableToList_ReceiverModification".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                236,
            ),
            unique_ptr_5918::release({
                *t_4.p() = make_unique_b01d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTest_IndexedInterceptorIterableToList_ReceiverModification_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test_vtable {
    pub destroy: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test),
    pub delete: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test),
    pub SetUp: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test),
    pub TearDown: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test),
    pub TestBody: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test),
    pub Setup: unsafe fn(
        *mut InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test_VTABLE: rt::Const<(
    rt::VTable<InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test_vtable {
        destroy: InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test::dtor,
        delete: |p0| unsafe {
            InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut enable_flag = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut enable_flag, &raw mut (*v8_flags.p()).fast_api_iterable_to_list, true);
        let _enable_flag = rt::guard(&raw mut enable_flag);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut data = rt::room!(InterceptorData);
        InterceptorData::ctor(&raw mut data);
        let _data = rt::guard(&raw mut data);
        let tmpl = CreateIterableToListInterceptorTemplate(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut data,
            true,
        );
        let ctor = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const tmpl),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let obj = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const ctor),
            TestWithContext::context(this as *const TestWithContext),
        ));
        TestWithContext::SetGlobalProperty(this as *mut TestWithContext, c"obj".as_ptr(), Local_Value::new_Object(obj));
        // Prototype property modifications that don't shadow length or
        // Symbol.iterator can be healed lazily.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Object.getPrototypeOf(obj).foo = 42;".as_ptr());
        CheckFastIterationResults(
            this as *mut TestWithContext,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            TestWithContext::context(this as *const TestWithContext),
            c"obj".as_ptr(),
            &raw mut data,
            true,
        );
        let i_obj = Cast_JSObject_JSReceiver_DirectHandle(
            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj), false),
            SourceLocation::CurrentIfDebug(),
        );
        let map = HeapObject::map(&raw const (*i_obj.op_arrow().op_arrow().op_arrow()).base.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsJSInterceptorMap(map)),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        288,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::IsJSInterceptorMap(map)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(JSInterceptorMap::supports_fast_iterable_to_list(
                    Cast_JSInterceptorMap_Map_Tagged(map, SourceLocation::CurrentIfDebug()).op_arrow(),
                )),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        290,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::Cast<i::JSInterceptorMap>(map)->supports_fast_iterable_to_list()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        // Modifying the length property invalidates the fast interceptor iteration.
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"Object.defineProperty(Object.getPrototypeOf(obj), 'length', {get: () => 0});".as_ptr(),
        );
        let initial_count = data.call_count;
        let res_from = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Array.from(obj)".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"res_from.As<Array>()->Length()".as_ptr(),
                &0,
                &Array::Length(Local_Array::op_arrow(&res_from.As_Array())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        300,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        let res_spread =
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"((...args) => args)(...obj)".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"res_spread.As<Array>()->Length()".as_ptr(),
                &0,
                &Array::Length(Local_Array::op_arrow(&res_spread.As_Array())),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        302,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"initial_count".as_ptr(),
                c"data.call_count".as_ptr(),
                &raw const initial_count,
                &raw const data.call_count,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        let i_obj = Cast_JSObject_JSReceiver_DirectHandle(
            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj), false),
            SourceLocation::CurrentIfDebug(),
        );
        let map = HeapObject::map(&raw const (*i_obj.op_arrow().op_arrow().op_arrow()).base.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsJSInterceptorMap(map)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, string);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        311,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::IsJSInterceptorMap(map)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(JSInterceptorMap::supports_fast_iterable_to_list(
                    Cast_JSInterceptorMap_Map_Tagged(map, SourceLocation::CurrentIfDebug()).op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, string);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        313,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::Cast<i::JSInterceptorMap>(map)->supports_fast_iterable_to_list()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
    }
}

pub static InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test_test_info_() {
    *InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3363);
        string::ctor_0(t_1.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IndexedInterceptorIterableToList_PrototypeModification".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                267,
            ),
            unique_ptr_3363::release({
                *t_4.p() = make_unique_ba95();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTest_IndexedInterceptorIterableToList_PrototypeModification_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test_vtable {
    pub destroy: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test),
    pub delete: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test),
    pub SetUp: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test),
    pub TearDown: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test),
    pub TestBody: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test),
    pub Setup: unsafe fn(
        *mut InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test_VTABLE: rt::Const<(
    rt::VTable<InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test_vtable {
        destroy: InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test::dtor,
        delete: |p0| unsafe {
            InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut enable_flag = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut enable_flag, &raw mut (*v8_flags.p()).fast_api_iterable_to_list, true);
        let _enable_flag = rt::guard(&raw mut enable_flag);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut data = rt::room!(InterceptorData);
        InterceptorData::ctor(&raw mut data);
        let _data = rt::guard(&raw mut data);
        let tmpl_no_cb = CreateIterableToListInterceptorTemplate(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut data,
            false,
        );
        let ctor_no_cb = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const tmpl_no_cb),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let obj_no_cb = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const ctor_no_cb),
            TestWithContext::context(this as *const TestWithContext),
        ));
        TestWithContext::SetGlobalProperty(
            this as *mut TestWithContext,
            c"obj_no_cb".as_ptr(),
            Local_Value::new_Object(obj_no_cb),
        );
        // Interceptor without callback uses slow path.
        CheckFastIterationResults(
            this as *mut TestWithContext,
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            TestWithContext::context(this as *const TestWithContext),
            c"obj_no_cb".as_ptr(),
            &raw mut data,
            false,
        );
    }
}

pub static InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test_test_info_() {
    *InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c25d);
        string::ctor_0(t_1.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IndexedInterceptorIterableToList_MissingCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    317,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                317,
            ),
            unique_ptr_c25d::release({
                *t_4.p() = make_unique_49ea();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTest_IndexedInterceptorIterableToList_MissingCallback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test_vtable {
    pub destroy: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test),
    pub delete: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test),
    pub SetUp: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test),
    pub TearDown: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test),
    pub TestBody: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test),
    pub Setup: unsafe fn(
        *mut InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test_VTABLE: rt::Const<(
    rt::VTable<InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test_vtable {
        destroy: InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test::dtor,
        delete: |p0| unsafe {
            InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut enable_flag = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut enable_flag, &raw mut (*v8_flags.p()).fast_api_iterable_to_list, true);
        let _enable_flag = rt::guard(&raw mut enable_flag);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut data = rt::room!(InterceptorData);
        InterceptorData::ctor(&raw mut data);
        let _data = rt::guard(&raw mut data);
        let tmpl = CreateIterableToListInterceptorTemplate(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut data,
            true,
        );
        let ctor = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const tmpl),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let obj = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const ctor),
            TestWithContext::context(this as *const TestWithContext),
        ));
        TestWithContext::SetGlobalProperty(this as *mut TestWithContext, c"obj".as_ptr(), Local_Value::new_Object(obj));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"data.call_count".as_ptr(),
                c"0".as_ptr(),
                &raw const data.call_count,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        // 1. Make sure the interceptor's prototype is still in setup mode.
        let prototype: Local_Object = Object::GetPrototype(Local_Object::op_arrow(&raw const obj)).As_Object();
        let i_prototype = Cast_JSObject_JSReceiver_DirectHandle(
            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const prototype), false),
            SourceLocation::CurrentIfDebug(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Map::is_dictionary_map(
                    HeapObject::map(&raw const (*i_prototype.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        350,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_prototype->map()->is_dictionary_map()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Map::should_be_fast_prototype_map(
                    HeapObject::map(&raw const (*i_prototype.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        351,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_prototype->map()->should_be_fast_prototype_map()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        // 2. Make Symbol.iterator mutable but keep the value unchanged.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"\n      var proto = Object.getPrototypeOf(obj);\n      proto[Symbol.iterator] = function() {};\n      proto[Symbol.iterator] = Array.prototype.values;\n    ".as_ptr());
        data.call_count = 0;
        // 3. Trigger fast path and let it switch the prototype to fast mode and
        // perform the necessary checks.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Array.from(obj);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"data.call_count".as_ptr(),
                c"1".as_ptr(),
                &raw const data.call_count,
                &1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        364,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Map::should_be_fast_prototype_map(
                    HeapObject::map(&raw const (*i_prototype.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        365,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_prototype->map()->should_be_fast_prototype_map()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"!false".as_ptr(),
                c"i_prototype->HasFastProperties()".as_ptr(),
                &true,
                &JSReceiver::HasFastProperties(i_prototype.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        // 4. Modify Symbol.iterator again, the fast path shouldn't be taken.
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"proto[Symbol.iterator] = function*() { yield 42; };".as_ptr(),
        );
        data.call_count = 0;
        // 5. Array.from should now use the custom iterator.
        let res = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Array.from(obj)".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"data.call_count".as_ptr(),
                c"0".as_ptr(),
                &raw const data.call_count,
                &0,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        375,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsArray(Local_Value::op_arrow(&raw const res))),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        376,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res->IsArray()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
        let arr: Local_Array = res.As_Array();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"arr->Length()".as_ptr(),
                &1,
                &Array::Length(Local_Array::op_arrow(&raw const arr)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"arr->Get(context(), 0).ToLocalChecked().As<Integer>()->Value()".as_ptr(),
                &42,
                &Integer::Value(Local_Integer::op_arrow(
                    &MaybeLocal_Value::ToLocalChecked(&mut Object::Get(
                        Local_Array::op_arrow(&raw const arr) as *mut Object,
                        TestWithContext::context(this as *const TestWithContext),
                        0,
                    ))
                    .As_Integer(),
                )),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
                return;
            }
        }
    }
}

pub static InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test_test_info_() {
    *InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5010);
        string::ctor_0(t_1.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IndexedInterceptorIterableToList_ValidityCellBypass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    334,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                334,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                334,
            ),
            unique_ptr_5010::release({
                *t_4.p() = make_unique_6fde();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTest_IndexedInterceptorIterableToList_ValidityCellBypass_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test_vtable {
    pub destroy:
        unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test),
    pub delete:
        unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test),
    pub SetUp:
        unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test),
    pub TearDown:
        unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test),
    pub TestBody:
        unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test),
    pub Setup: unsafe fn(
        *mut InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test_VTABLE:
    rt::Const<(
        rt::VTable<InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test_vtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test_vtable {
        destroy: InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test::dtor,
        delete: |p0| unsafe {
            InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut enable_flag = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut enable_flag, &raw mut (*v8_flags.p()).fast_api_iterable_to_list, true);
        let _enable_flag = rt::guard(&raw mut enable_flag);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut data = rt::room!(InterceptorData);
        InterceptorData::ctor(&raw mut data);
        let _data = rt::guard(&raw mut data);
        let tmpl = CreateIterableToListInterceptorTemplate(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut data,
            true,
        );
        let ctor = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const tmpl),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let obj = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const ctor),
            TestWithContext::context(this as *const TestWithContext),
        ));
        TestWithContext::SetGlobalProperty(this as *mut TestWithContext, c"obj".as_ptr(), Local_Value::new_Object(obj));
        let prototype: Local_Object = Object::GetPrototype(Local_Object::op_arrow(&raw const obj)).As_Object();
        let i_prototype = Cast_JSObject_JSReceiver_DirectHandle(
            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const prototype), false),
            SourceLocation::CurrentIfDebug(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Map::is_dictionary_map(
                    HeapObject::map(&raw const (*i_prototype.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        401,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_prototype->map()->is_dictionary_map()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Map::should_be_fast_prototype_map(
                    HeapObject::map(&raw const (*i_prototype.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                )),
                expected_result: false,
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        402,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_prototype->map()->should_be_fast_prototype_map()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        // Accessing a property on the prototype via LoadIC (without calling
        // Array.from or spread) must transition the prototype out of setup mode.
        let res = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"obj.length".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"res.As<Integer>()->Value()".as_ptr(),
                &3,
                &Integer::Value(Local_Integer::op_arrow(&res.As_Integer())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        407,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"data.call_count".as_ptr(),
                &0,
                &raw const data.call_count,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        408,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Map::should_be_fast_prototype_map(
                    HeapObject::map(&raw const (*i_prototype.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        409,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_prototype->map()->should_be_fast_prototype_map()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"!false".as_ptr(),
                c"i_prototype->HasFastProperties()".as_ptr(),
                &true,
                &JSReceiver::HasFastProperties(i_prototype.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        411,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
    }
}

pub static InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test_test_info_()
 {
    *InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c88c);
        string::ctor_0(t_1.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    387,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                387,
            ),
            unique_ptr_c88c::release({
                *t_4.p() = make_unique_83ab();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTest_IndexedInterceptorIterableToList_PrototypeBecomesFastOnPropertyAccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test_vtable {
    pub destroy: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test),
    pub delete: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test),
    pub SetUp: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test),
    pub TearDown: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test),
    pub TestBody: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test),
    pub Setup: unsafe fn(
        *mut InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test_VTABLE: rt::Const<(
    rt::VTable<InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test_vtable {
        destroy: InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test::dtor,
        delete: |p0| unsafe {
            InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut enable_flag = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut enable_flag, &raw mut (*v8_flags.p()).fast_api_iterable_to_list, true);
        let _enable_flag = rt::guard(&raw mut enable_flag);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut data = rt::room!(InterceptorData);
        InterceptorData::ctor(&raw mut data);
        let _data = rt::guard(&raw mut data);
        let tmpl = CreateIterableToListInterceptorTemplate(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut data,
            true,
        );
        let ctor = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const tmpl),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let obj = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const ctor),
            TestWithContext::context(this as *const TestWithContext),
        ));
        TestWithContext::SetGlobalProperty(this as *mut TestWithContext, c"obj".as_ptr(), Local_Value::new_Object(obj));
        // 1. Trigger fast path and create validity cell.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Array.from(obj);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"data.call_count".as_ptr(),
                c"1".as_ptr(),
                &raw const data.call_count,
                &1,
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
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        427,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        // 2. Change prototype to an object with a custom iterator.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"\n      var custom_proto = {\n        [Symbol.iterator]: function*() { yield 99; }\n      };\n      Object.setPrototypeOf(obj, custom_proto);\n    ".as_ptr());
        data.call_count = 0;
        // 3. Array.from should not take the fast path and must use the custom
        // iterator.
        let res = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Array.from(obj)".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"data.call_count".as_ptr(),
                c"0".as_ptr(),
                &raw const data.call_count,
                &0,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        441,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsArray(Local_Value::op_arrow(&raw const res))),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        442,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res->IsArray()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        let arr: Local_Array = res.As_Array();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"arr->Length()".as_ptr(),
                &1,
                &Array::Length(Local_Array::op_arrow(&raw const arr)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        444,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"99".as_ptr(),
                c"arr->Get(context(), 0).ToLocalChecked().As<Integer>()->Value()".as_ptr(),
                &99,
                &Integer::Value(Local_Integer::op_arrow(
                    &MaybeLocal_Value::ToLocalChecked(&mut Object::Get(
                        Local_Array::op_arrow(&raw const arr) as *mut Object,
                        TestWithContext::context(this as *const TestWithContext),
                        0,
                    ))
                    .As_Integer(),
                )),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        445,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
        // 4. Change prototype to null.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Object.setPrototypeOf(obj, null);".as_ptr());
        data.call_count = 0;
        let res_null = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Array.from(obj)".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"data.call_count".as_ptr(),
                c"0".as_ptr(),
                &raw const data.call_count,
                &0,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        451,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsArray(Local_Value::op_arrow(
                    &raw const res_null,
                ))),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, string);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        452,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_null->IsArray()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"res_null.As<Array>()->Length()".as_ptr(),
                &0,
                &Array::Length(Local_Array::op_arrow(&res_null.As_Array())),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
                return;
            }
        }
        let is_error = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"\n      try {\n        ((...args) => args)(...obj);\n        false;\n      } catch (e) {\n        e instanceof TypeError;\n      }\n    ".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsTrue(Local_Value::op_arrow(
                    &raw const is_error,
                ))),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, string);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        463,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_30.p(),
                                &raw const gtest_are_.assertion_result,
                                c"is_error->IsTrue()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
                return;
            }
        }
    }
}

pub static InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test_test_info_() {
    *InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82c8);
        string::ctor_0(t_1.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IndexedInterceptorIterableToList_SetPrototypeBypass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    414,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                414,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                414,
            ),
            unique_ptr_82c8::release({
                *t_4.p() = make_unique_6087();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTest_IndexedInterceptorIterableToList_SetPrototypeBypass_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test_vtable {
    pub destroy: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test),
    pub delete: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test),
    pub SetUp: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test),
    pub TearDown: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test),
    pub TestBody: unsafe fn(*mut InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test),
    pub Setup: unsafe fn(
        *mut InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test_VTABLE: rt::Const<(
    rt::VTable<InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test_vtable {
        destroy: InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test::dtor,
        delete: |p0| unsafe {
            InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut enable_flag = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut enable_flag, &raw mut (*v8_flags.p()).fast_api_iterable_to_list, true);
        let _enable_flag = rt::guard(&raw mut enable_flag);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let mut data = rt::room!(InterceptorData);
        InterceptorData::ctor(&raw mut data);
        let _data = rt::guard(&raw mut data);
        let tmpl = CreateIterableToListInterceptorTemplate(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut data,
            true,
        );
        let ctor = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const tmpl),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let obj = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const ctor),
            TestWithContext::context(this as *const TestWithContext),
        ));
        TestWithContext::SetGlobalProperty(this as *mut TestWithContext, c"obj".as_ptr(), Local_Value::new_Object(obj));
        // Invalidate the ArrayIterator protector.
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"Object.getPrototypeOf([][Symbol.iterator]()).next = function(){return {done:true}};".as_ptr(),
        );
        let initial_count = data.call_count;
        let res_from = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"Array.from(obj)".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsArray(Local_Value::op_arrow(
                    &raw const res_from,
                ))),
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
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        486,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_from->IsArray()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let arr_from: Local_Array = res_from.As_Array();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"arr_from->Length()".as_ptr(),
                &0,
                &Array::Length(Local_Array::op_arrow(&raw const arr_from)),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        488,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let res_spread = v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"((...a)=>a)(...obj)".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsArray(Local_Value::op_arrow(
                    &raw const res_spread,
                ))),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            __size_: 48,
                        },
                        491,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_spread->IsArray()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        let arr_spread: Local_Array = res_spread.As_Array();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"arr_spread->Length()".as_ptr(),
                &0,
                &Array::Length(Local_Array::op_arrow(&raw const arr_spread)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        493,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"initial_count".as_ptr(),
                c"data.call_count".as_ptr(),
                &raw const initial_count,
                &raw const data.call_count,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        495,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
    }
}

pub static InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test_test_info_() {
    *InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a379);
        string::ctor_0(t_1.p(), c"InterceptorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IndexedInterceptorIterableToList_ArrayIteratorProtector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    467,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                467,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                467,
            ),
            unique_ptr_a379::release({
                *t_4.p() = make_unique_58e9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorTest_IndexedInterceptorIterableToList_ArrayIteratorProtector_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub const kTestInterceptorTag: u16 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorLoggingTest {
    pub base: TestWithNativeContext,
    pub log_is_empty_: bool,
    pub log_: stringstream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorLoggingTest_vtable {
    pub destroy: unsafe fn(*mut InterceptorLoggingTest),
    pub delete: unsafe fn(*mut InterceptorLoggingTest),
    pub SetUp: unsafe fn(*mut InterceptorLoggingTest),
    pub TearDown: unsafe fn(*mut InterceptorLoggingTest),
    pub TestBody: unsafe fn(*mut InterceptorLoggingTest),
    pub Setup: unsafe fn(*mut InterceptorLoggingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorLoggingTest_VTABLE: rt::Const<(rt::VTable<InterceptorLoggingTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterceptorLoggingTest_vtable {
            destroy: InterceptorLoggingTest::dtor,
            delete: |p0| unsafe {
                InterceptorLoggingTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: InterceptorLoggingTest::SetUp,
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl InterceptorLoggingTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const InterceptorLoggingTest_VTABLE.0.0.slots as *const rt::Table;
        stringstream::dtor(&raw mut (*this).log_);
        TestWithNativeContext::dtor(this as *mut TestWithNativeContext);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = &raw const InterceptorLoggingTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).log_is_empty_ = false;
        stringstream::ctor(&raw mut (*this).log_);
    }

    pub const kTestIndex: i32 = 0;

    #[inline]
    pub unsafe fn NamedPropertyGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::LogCallback_Value(info, c"named getter".as_ptr());
        intercepted::kNo
    }

    pub unsafe fn NamedPropertyGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedPropertyGetter(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn NamedPropertySetter(
        name: Local_Name,
        value: Local_Value,
        info: *const PropertyCallbackInfo_Boolean,
    ) -> Intercepted {
        Self::LogCallback_Boolean(info, c"named setter".as_ptr());
        intercepted::kNo
    }

    pub unsafe fn NamedPropertySetter_plain(
        p0: usize,
        p1: usize,
        p2: *const PropertyCallbackInfo_Boolean,
    ) -> Intercepted {
        Self::NamedPropertySetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn NamedPropertyQuery(name: Local_Name, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        Self::LogCallback_Integer(info, c"named query".as_ptr());
        intercepted::kNo
    }

    pub unsafe fn NamedPropertyQuery_plain(p0: usize, p1: *const PropertyCallbackInfo_Integer) -> Intercepted {
        Self::NamedPropertyQuery(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn NamedPropertyDeleter(name: Local_Name, info: *const PropertyCallbackInfo_Boolean) -> Intercepted {
        Self::LogCallback_Boolean(info, c"named deleter".as_ptr());
        intercepted::kNo
    }

    pub unsafe fn NamedPropertyDeleter_plain(p0: usize, p1: *const PropertyCallbackInfo_Boolean) -> Intercepted {
        Self::NamedPropertyDeleter(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn NamedPropertyEnumerator(info: *const PropertyCallbackInfo_Array) {
        Self::LogCallback_Array(info, c"named enumerator".as_ptr());
    }

    #[inline]
    pub unsafe fn NamedPropertyDefiner(
        name: Local_Name,
        desc: *const PropertyDescriptor,
        info: *const PropertyCallbackInfo_Boolean,
    ) -> Intercepted {
        Self::LogCallback_Boolean(info, c"named definer".as_ptr());
        intercepted::kNo
    }

    pub unsafe fn NamedPropertyDefiner_plain(
        p0: usize,
        p1: *const PropertyDescriptor,
        p2: *const PropertyCallbackInfo_Boolean,
    ) -> Intercepted {
        Self::NamedPropertyDefiner(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn NamedPropertyDescriptor(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::LogCallback_Value(info, c"named descriptor".as_ptr());
        intercepted::kNo
    }

    pub unsafe fn NamedPropertyDescriptor_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::NamedPropertyDescriptor(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn IndexedPropertyGetter(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::LogCallback_Value(info, c"indexed getter".as_ptr());
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn IndexedPropertySetter(
        index: u32,
        value: Local_Value,
        info: *const PropertyCallbackInfo_Boolean,
    ) -> Intercepted {
        Self::LogCallback_Boolean(info, c"indexed setter".as_ptr());
        intercepted::kNo
    }

    pub unsafe fn IndexedPropertySetter_plain(
        p0: u32,
        p1: usize,
        p2: *const PropertyCallbackInfo_Boolean,
    ) -> Intercepted {
        Self::IndexedPropertySetter(p0, rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn IndexedPropertyQuery(index: u32, info: *const PropertyCallbackInfo_Integer) -> Intercepted {
        Self::LogCallback_Integer(info, c"indexed query".as_ptr());
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn IndexedPropertyDeleter(index: u32, info: *const PropertyCallbackInfo_Boolean) -> Intercepted {
        Self::LogCallback_Boolean(info, c"indexed deleter".as_ptr());
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn IndexedPropertyEnumerator(info: *const PropertyCallbackInfo_Array) {
        Self::LogCallback_Array(info, c"indexed enumerator".as_ptr());
    }

    #[inline]
    pub unsafe fn IndexedPropertyDefiner(
        index: u32,
        desc: *const PropertyDescriptor,
        info: *const PropertyCallbackInfo_Boolean,
    ) -> Intercepted {
        Self::LogCallback_Boolean(info, c"indexed definer".as_ptr());
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn IndexedPropertyDescriptor(index: u32, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::LogCallback_Value(info, c"indexed descriptor".as_ptr());
        intercepted::kNo
    }

    #[inline]
    pub unsafe fn LogCallback_Array(info: *const PropertyCallbackInfo_Array, callback_name: *const i8) {
        let test = Object::GetAlignedPointerFromInternalField(
            Local_Object::op_arrow(&PropertyCallbackInfo_Array::Holder(info)),
            Self::kTestIndex,
            kTestInterceptorTag,
        ) as *mut Self;
        Self::Log(test, callback_name);
    }

    #[inline]
    pub unsafe fn LogCallback_Boolean(info: *const PropertyCallbackInfo_Boolean, callback_name: *const i8) {
        let test = Object::GetAlignedPointerFromInternalField(
            Local_Object::op_arrow(&PropertyCallbackInfo_Boolean::Holder(info)),
            Self::kTestIndex,
            kTestInterceptorTag,
        ) as *mut Self;
        Self::Log(test, callback_name);
    }

    #[inline]
    pub unsafe fn LogCallback_Integer(info: *const PropertyCallbackInfo_Integer, callback_name: *const i8) {
        let test = Object::GetAlignedPointerFromInternalField(
            Local_Object::op_arrow(&PropertyCallbackInfo_Integer::Holder(info)),
            Self::kTestIndex,
            kTestInterceptorTag,
        ) as *mut Self;
        Self::Log(test, callback_name);
    }

    #[inline]
    pub unsafe fn LogCallback_Value(info: *const PropertyCallbackInfo_Value, callback_name: *const i8) {
        let test = Object::GetAlignedPointerFromInternalField(
            Local_Object::op_arrow(&PropertyCallbackInfo_Value::Holder(info)),
            Self::kTestIndex,
            kTestInterceptorTag,
        ) as *mut Self;
        Self::Log(test, callback_name);
    }

    #[inline]
    pub unsafe fn Log(this: *mut Self, callback_name: *const i8) {
        if (*this).log_is_empty_ {
            (*this).log_is_empty_ = false;
        } else {
            op_shl_char_traits_i8_i8_ptr((&raw mut (*this).log_ as *mut u8).add(16) as *mut ostream, c", ".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr((&raw mut (*this).log_ as *mut u8).add(16) as *mut ostream, callback_name);
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {
        // Set up the object that supports full interceptors.
        let templ = ObjectTemplate::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            Local_FunctionTemplate::new(),
        );
        ObjectTemplate::SetInternalFieldCount(Local_ObjectTemplate::op_arrow(&raw const templ), 1);
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            &NamedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::NamedPropertyGetter_plain),
                Some(Self::NamedPropertySetter_plain),
                Some(Self::NamedPropertyQuery_plain),
                Some(Self::NamedPropertyDeleter_plain),
                Some(Self::NamedPropertyEnumerator),
                Some(Self::NamedPropertyDefiner_plain),
                Some(Self::NamedPropertyDescriptor_plain),
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
        );
        ObjectTemplate::SetHandler_IndexedPropertyHandlerConfiguration_ref(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            &IndexedPropertyHandlerConfiguration::new_fn_fn_fn_fn_fn_fn_fn_Local_Data_PropertyHandler(
                Some(Self::IndexedPropertyGetter),
                Some(Self::IndexedPropertySetter_plain),
                Some(Self::IndexedPropertyQuery),
                Some(Self::IndexedPropertyDeleter),
                Some(Self::IndexedPropertyEnumerator),
                Some(Self::IndexedPropertyDefiner),
                Some(Self::IndexedPropertyDescriptor),
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
        );
        let instance = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            TestWithContext::context(this as *const TestWithContext),
        ));
        Object::SetAlignedPointerInInternalField(
            Local_Object::op_arrow(&raw const instance),
            Self::kTestIndex,
            this as *mut rt::c_void,
            kTestInterceptorTag,
        );
        TestWithContext::SetGlobalProperty(
            this as *mut TestWithContext,
            c"obj".as_ptr(),
            Local_Value::new_Object(instance),
        );
    }

    #[inline]
    pub unsafe fn Run(ret: *mut string, this: *mut Self, script: *const i8) {
        (*this).log_is_empty_ = true;
        {
            rt::temp!(t_1, string);
            string::ctor(t_1.p());
            stringstream::str__string_ref(&raw mut (*this).log_, t_1.live());
        }
        ios::clear(rt::virtual_base::<stringstream, ios>(&raw mut (*this).log_, -3), ios_base::goodbit);
        TestWithNativeContext::RunJS_Object(this as *mut TestWithNativeContext, script);
        stringstream::str__const(ret, &raw const (*this).log_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorLoggingTest_DispatchTest_Test {
    pub base: InterceptorLoggingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorLoggingTest_DispatchTest_Test_vtable {
    pub destroy: unsafe fn(*mut InterceptorLoggingTest_DispatchTest_Test),
    pub delete: unsafe fn(*mut InterceptorLoggingTest_DispatchTest_Test),
    pub SetUp: unsafe fn(*mut InterceptorLoggingTest_DispatchTest_Test),
    pub TearDown: unsafe fn(*mut InterceptorLoggingTest_DispatchTest_Test),
    pub TestBody: unsafe fn(*mut InterceptorLoggingTest_DispatchTest_Test),
    pub Setup: unsafe fn(*mut InterceptorLoggingTest_DispatchTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterceptorLoggingTest_DispatchTest_Test_VTABLE: rt::Const<(
    rt::VTable<InterceptorLoggingTest_DispatchTest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterceptorLoggingTest_DispatchTest_Test_vtable {
        destroy: InterceptorLoggingTest_DispatchTest_Test::dtor,
        delete: |p0| unsafe {
            InterceptorLoggingTest_DispatchTest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { InterceptorLoggingTest::SetUp(p0 as *mut InterceptorLoggingTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterceptorLoggingTest_DispatchTest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterceptorLoggingTest_DispatchTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InterceptorLoggingTest::ctor(this as *mut InterceptorLoggingTest);
        *(this as *mut *const rt::Table) =
            &raw const InterceptorLoggingTest_DispatchTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_8867e(
                    &raw mut gtest_ar,
                    c"Run(\"for (var p in obj) {}\")".as_ptr(),
                    c"\"indexed enumerator, named enumerator\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_1.p(),
                            this as *mut InterceptorLoggingTest,
                            c"for (var p in obj) {}".as_ptr(),
                        );
                        t_1.live()
                    },
                    c"indexed enumerator, named enumerator".as_ptr() as *const [i8; 37],
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        651,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_8867e(
                    &raw mut gtest_ar,
                    c"Run(\"Object.keys(obj)\")".as_ptr(),
                    c"\"indexed enumerator, named enumerator\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_5.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.keys(obj)".as_ptr(),
                        );
                        t_5.live()
                    },
                    c"indexed enumerator, named enumerator".as_ptr() as *const [i8; 37],
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_aa1bc(
                    &raw mut gtest_ar,
                    c"Run(\"obj.foo\")".as_ptr(),
                    c"\"named getter\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(t_9.p(), this as *mut InterceptorLoggingTest, c"obj.foo".as_ptr());
                        t_9.live()
                    },
                    c"named getter".as_ptr() as *const [i8; 13],
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        654,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_13, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_b87ef(
                    &raw mut gtest_ar,
                    c"Run(\"obj[42]\")".as_ptr(),
                    c"\"indexed getter\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(t_13.p(), this as *mut InterceptorLoggingTest, c"obj[42]".as_ptr());
                        t_13.live()
                    },
                    c"indexed getter".as_ptr() as *const [i8; 15],
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        655,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_97832(
                    &raw mut gtest_ar,
                    c"Run(\"obj.foo = null\")".as_ptr(),
                    c"\"named setter, named descriptor, named query\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_17.p(),
                            this as *mut InterceptorLoggingTest,
                            c"obj.foo = null".as_ptr(),
                        );
                        t_17.live()
                    },
                    c"named setter, named descriptor, named query".as_ptr() as *const [i8; 44],
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        658,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_21, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_733b0(
                    &raw mut gtest_ar,
                    c"Run(\"obj[42] = null\")".as_ptr(),
                    c"\"indexed setter, indexed descriptor, indexed query\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_21.p(),
                            this as *mut InterceptorLoggingTest,
                            c"obj[42] = null".as_ptr(),
                        );
                        t_21.live()
                    },
                    c"indexed setter, indexed descriptor, indexed query".as_ptr() as *const [i8; 50],
                );
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        660,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_25, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_6def4(
                    &raw mut gtest_ar,
                    c"Run(\"Object.getOwnPropertyDescriptor(obj, 'foo')\")".as_ptr(),
                    c"\"named descriptor\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_25.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.getOwnPropertyDescriptor(obj, 'foo')".as_ptr(),
                        );
                        t_25.live()
                    },
                    c"named descriptor".as_ptr() as *const [i8; 17],
                );
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        663,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_59823(
                    &raw mut gtest_ar,
                    c"Run(\"Object.getOwnPropertyDescriptor(obj, 42)\")".as_ptr(),
                    c"\"indexed descriptor\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_29.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.getOwnPropertyDescriptor(obj, 42)".as_ptr(),
                        );
                        t_29.live()
                    },
                    c"indexed descriptor".as_ptr() as *const [i8; 19],
                );
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        666,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_33, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_876ab(
                    &raw mut gtest_ar,
                    c"Run(\"Object.defineProperty(obj, 'foo', {value: 42})\")".as_ptr(),
                    c"\"named descriptor, named definer, named setter\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_33.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.defineProperty(obj, 'foo', {value: 42})".as_ptr(),
                        );
                        t_33.live()
                    },
                    c"named descriptor, named definer, named setter".as_ptr() as *const [i8; 46],
                );
            }
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        669,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_37, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_bb064(
                    &raw mut gtest_ar,
                    c"Run(\"Object.defineProperty(obj, 'foo', {get(){} })\")".as_ptr(),
                    c"\"named descriptor, named definer\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_37.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.defineProperty(obj, 'foo', {get(){} })".as_ptr(),
                        );
                        t_37.live()
                    },
                    c"named descriptor, named definer".as_ptr() as *const [i8; 32],
                );
            }
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        671,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_41, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_bb064(
                    &raw mut gtest_ar,
                    c"Run(\"Object.defineProperty(obj, 'foo', {set(value){}})\")".as_ptr(),
                    c"\"named descriptor, named definer\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_41.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.defineProperty(obj, 'foo', {set(value){}})".as_ptr(),
                        );
                        t_41.live()
                    },
                    c"named descriptor, named definer".as_ptr() as *const [i8; 32],
                );
            }
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        673,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_45, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_bb064(
                    &raw mut gtest_ar,
                    c"Run(\"Object.defineProperty(obj, 'foo', {get(){}, set(value){}})\")".as_ptr(),
                    c"\"named descriptor, named definer\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_45.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.defineProperty(obj, 'foo', {get(){}, set(value){}})".as_ptr(),
                        );
                        t_45.live()
                    },
                    c"named descriptor, named definer".as_ptr() as *const [i8; 32],
                );
            }
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        675,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_49, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_fc0d2(
                    &raw mut gtest_ar,
                    c"Run(\"Object.defineProperty(obj, 42, {value: 'foo'})\")".as_ptr(),
                    c"\"indexed descriptor, \" \"indexed definer, indexed setter\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_49.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.defineProperty(obj, 42, {value: 'foo'})".as_ptr(),
                        );
                        t_49.live()
                    },
                    c"indexed descriptor, indexed definer, indexed setter".as_ptr() as *const [i8; 52],
                );
            }
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        680,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_53, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_e73d8(
                    &raw mut gtest_ar,
                    c"Run(\"Object.prototype.propertyIsEnumerable.call(obj, 'a')\")".as_ptr(),
                    c"\"named query\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_53.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.prototype.propertyIsEnumerable.call(obj, 'a')".as_ptr(),
                        );
                        t_53.live()
                    },
                    c"named query".as_ptr() as *const [i8; 12],
                );
            }
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        683,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_57, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_52a31(
                    &raw mut gtest_ar,
                    c"Run(\"Object.prototype.propertyIsEnumerable.call(obj, 42)\")".as_ptr(),
                    c"\"indexed query\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_57.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.prototype.propertyIsEnumerable.call(obj, 42)".as_ptr(),
                        );
                        t_57.live()
                    },
                    c"indexed query".as_ptr() as *const [i8; 14],
                );
            }
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        685,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_61, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_e73d8(
                    &raw mut gtest_ar,
                    c"Run(\"Object.prototype.hasOwnProperty.call(obj, 'a')\")".as_ptr(),
                    c"\"named query\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_61.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.prototype.hasOwnProperty.call(obj, 'a')".as_ptr(),
                        );
                        t_61.live()
                    },
                    c"named query".as_ptr() as *const [i8; 12],
                );
            }
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor(
                        t_64.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        688,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_65, string);
                EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_52a31(
                    &raw mut gtest_ar,
                    c"Run(\"Object.prototype.hasOwnProperty.call(obj, '42')\")".as_ptr(),
                    c"\"indexed query\"".as_ptr(),
                    {
                        InterceptorLoggingTest::Run(
                            t_65.p(),
                            this as *mut InterceptorLoggingTest,
                            c"Object.prototype.hasOwnProperty.call(obj, '42')".as_ptr(),
                        );
                        t_65.live()
                    },
                    c"indexed query".as_ptr() as *const [i8; 14],
                );
            }
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_66, Message);
                    rt::temp!(t_68, AssertHelper);
                    Message::ctor(t_66.p());
                    let a_67 = t_66.live() as *const Message;
                    AssertHelper::ctor(
                        t_68.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                        690,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_68.live(), a_67);
                }
            }
        }
    }
}

pub static InterceptorLoggingTest_DispatchTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InterceptorLoggingTest_DispatchTest_Test_test_info_() {
    *InterceptorLoggingTest_DispatchTest_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c1fd);
        string::ctor_0(t_1.p(), c"InterceptorLoggingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DispatchTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    649,
                );
                t_2.live()
            },
            GetTypeId_InterceptorLoggingTest(),
            SuiteApiResolver_InterceptorLoggingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                649,
            ),
            SuiteApiResolver_InterceptorLoggingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/interceptor-unittest.cc".as_ptr(),
                649,
            ),
            unique_ptr_c1fd::release({
                *t_4.p() = make_unique_c639();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterceptorLoggingTest_DispatchTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterceptorLoggingTest::dtor(this as *mut InterceptorLoggingTest); }
}
