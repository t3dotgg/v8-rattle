// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/runtime/runtime-debug-unittest.cc

use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{String_, String__WriteFlags};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_1c4d_d1c4d, make_unique_T_712, unique_ptr_7b2d, unique_ptr_bff0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::oddball::Null;
use crate::src::objects::union::JSAny;
use crate::src::runtime::runtime::Runtime;
use crate::src::wasm::value_type::kWasmAnyRef;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_objects::{WasmDispatchTable, WasmTableObject, WasmTrustedInstanceData};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGE_u32_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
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
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTest_ReturnsPrototype_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTest_ReturnsPrototype_Test_vtable {
    pub destroy: unsafe fn(*mut RuntimeTest_ReturnsPrototype_Test),
    pub delete: unsafe fn(*mut RuntimeTest_ReturnsPrototype_Test),
    pub SetUp: unsafe fn(*mut RuntimeTest_ReturnsPrototype_Test),
    pub TearDown: unsafe fn(*mut RuntimeTest_ReturnsPrototype_Test),
    pub TestBody: unsafe fn(*mut RuntimeTest_ReturnsPrototype_Test),
    pub Setup: unsafe fn(*mut RuntimeTest_ReturnsPrototype_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RuntimeTest_ReturnsPrototype_Test_VTABLE: rt::Const<
    (rt::VTable<RuntimeTest_ReturnsPrototype_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RuntimeTest_ReturnsPrototype_Test_vtable {
        destroy: RuntimeTest_ReturnsPrototype_Test::dtor,
        delete: |p0| unsafe {
            RuntimeTest_ReturnsPrototype_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RuntimeTest_ReturnsPrototype_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RuntimeTest_ReturnsPrototype_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RuntimeTest_ReturnsPrototype_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let object = Object::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let i_result = DirectHandle::<JSArray>::internal_new_T_674_f08ef(
            Runtime::GetInternalProperties(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<crate::src::objects::objects::Object>::new_T_669::<JSReceiver>(
                    Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const object), false),
                ),
            )
            .ToHandleChecked(),
        );
        let result = Utils::ToLocal_DirectHandle_JSArray(i_result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_u32_u32(
                &raw mut gtest_ar,
                c"result->Length()".as_ptr(),
                c"1u".as_ptr(),
                &Array::Length(Local::<Array>::op_arrow(&raw const result)),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        rt::local!(name_buffer, [i8; 100]);
        String_::WriteUtf8(
            Local::<String_>::op_arrow(
                &MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                    Local::<Array>::op_arrow(&raw const result) as *mut Object,
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    0,
                ))
                .v8_As_const_432_fa655::<String_>(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            name_buffer as *mut i8,
            size_of::<[i8; 100]>(),
            String__WriteFlags::kNullTerminate as i32,
            std::ptr::null_mut::<usize>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_4, string);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<14>(
                    &raw mut gtest_ar,
                    c"\"[[Prototype]]\"".as_ptr(),
                    c"std::string(name_buffer)".as_ptr(),
                    c"[[Prototype]]".as_ptr() as *const [i8; 14],
                    {
                        string::ctor_0(t_4.p(), name_buffer as *const i8, rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static RuntimeTest_ReturnsPrototype_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RuntimeTest_ReturnsPrototype_Test_test_info_() {
    *RuntimeTest_ReturnsPrototype_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7b2d);
        string::ctor_0(t_1.p(), c"RuntimeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnsPrototype".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_7b2d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RuntimeTest_ReturnsPrototype_Test>>(TestFactoryImpl::<
                    RuntimeTest_ReturnsPrototype_Test,
                >::internal_new_b8b9c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RuntimeTest_ReturnsPrototype_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn AccessCheck(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    false
}

pub unsafe fn AccessCheck_plain(p0: usize, p1: usize, p2: usize) -> bool {
    AccessCheck(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test_vtable {
    pub destroy: unsafe fn(*mut RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test),
    pub delete: unsafe fn(*mut RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test),
    pub SetUp: unsafe fn(*mut RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test),
    pub TearDown: unsafe fn(*mut RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test),
    pub TestBody: unsafe fn(*mut RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test),
    pub Setup: unsafe fn(
        *mut RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test_VTABLE: rt::Const<(
    rt::VTable<RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test_vtable {
        destroy: RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test::dtor,
        delete: |p0| unsafe {
            RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let object_template = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::SetAccessCheckCallback(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            Some(AccessCheck_plain),
            Local::<Value>::new(),
        );
        let object = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let i_result = DirectHandle::<JSArray>::internal_new_T_674_f08ef(
            Runtime::GetInternalProperties(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<crate::src::objects::objects::Object>::new_T_669::<JSReceiver>(
                    Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const object), false),
                ),
            )
            .ToHandleChecked(),
        );
        let result = Utils::ToLocal_DirectHandle_JSArray(i_result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"result->Length()".as_ptr(),
                &0,
                &Array::Length(Local::<Array>::op_arrow(&raw const result)),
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
                        c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test_test_info_() {
    *RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bff0);
        string::ctor_0(t_1.p(), c"RuntimeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoesNotReturnPrototypeWhenInacessible".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                45,
            ),
            unique_ptr_bff0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test>>(
                    TestFactoryImpl::<RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test>::internal_new_b4356(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RuntimeTest_DoesNotReturnPrototypeWhenInacessible_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTest_WasmTableWithoutInstance_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTest_WasmTableWithoutInstance_Test_vtable {
    pub destroy: unsafe fn(*mut RuntimeTest_WasmTableWithoutInstance_Test),
    pub delete: unsafe fn(*mut RuntimeTest_WasmTableWithoutInstance_Test),
    pub SetUp: unsafe fn(*mut RuntimeTest_WasmTableWithoutInstance_Test),
    pub TearDown: unsafe fn(*mut RuntimeTest_WasmTableWithoutInstance_Test),
    pub TestBody: unsafe fn(*mut RuntimeTest_WasmTableWithoutInstance_Test),
    pub Setup: unsafe fn(*mut RuntimeTest_WasmTableWithoutInstance_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RuntimeTest_WasmTableWithoutInstance_Test_VTABLE: rt::Const<(
    rt::VTable<RuntimeTest_WasmTableWithoutInstance_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RuntimeTest_WasmTableWithoutInstance_Test_vtable {
        destroy: RuntimeTest_WasmTableWithoutInstance_Test::dtor,
        delete: |p0| unsafe {
            RuntimeTest_WasmTableWithoutInstance_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RuntimeTest_WasmTableWithoutInstance_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RuntimeTest_WasmTableWithoutInstance_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RuntimeTest_WasmTableWithoutInstance_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let initial: u32 = 1;
        let has_maximum = false;
        let maximum: u32 = u32::MAX;
        let table = WasmTableObject::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<WasmTrustedInstanceData>::new(),
            kWasmAnyRef.base.to_ValueType(),
            kWasmAnyRef.base.to_CanonicalValueType(),
            initial,
            has_maximum,
            maximum as usize,
            DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(Isolate::factory(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )) as *mut FactoryBase<Factory>),
            ),
            address_type::kI32,
            std::ptr::null_mut::<DirectHandle<WasmDispatchTable>>(),
            MaybeDirectHandle::<Map>::new(),
        );
        let result = MaybeDirectHandle::<JSArray>::internal_new_T_271_1b3f5(Runtime::GetInternalProperties(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<crate::src::objects::objects::Object>::new_T_669::<WasmTableObject>(table),
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.is_null()),
                expected_result: false,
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        72,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.is_null()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        // ["[[Prototype]]", <map>, "[[Entries]]", <entries>]
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"result.ToHandleChecked()->elements()->length().value()".as_ptr(),
                &4,
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                    JSObject::elements(result.ToHandleChecked().op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const JSObject)
                    .op_arrow(),
                )),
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
                        c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let entries = DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_f08ef(
            crate::src::objects::objects::Object::GetElement(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSArray>(result.ToHandleChecked()),
                3,
            )
            .ToHandleChecked(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Cast<JSArray>(*entries)->elements()->length().value()".as_ptr(),
                &1,
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                    JSObject::elements(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSArray>(
                            entries.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow() as *const JSObject,
                    )
                    .op_arrow(),
                )),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static RuntimeTest_WasmTableWithoutInstance_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RuntimeTest_WasmTableWithoutInstance_Test_test_info_() {
    *RuntimeTest_WasmTableWithoutInstance_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_1c4d_d1c4d);
            string::ctor_0(t_1.p(), c"RuntimeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WasmTableWithoutInstance".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        62,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                    62,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/runtime/runtime-debug-unittest.cc".as_ptr(),
                    62,
                ),
                __Cr_unique_ptr_1c4d_d1c4d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RuntimeTest_WasmTableWithoutInstance_Test>>(
                        TestFactoryImpl::<RuntimeTest_WasmTableWithoutInstance_Test>::internal_new_ad466(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RuntimeTest_WasmTableWithoutInstance_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
