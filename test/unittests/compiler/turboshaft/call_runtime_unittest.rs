// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/call-runtime-unittest.cc

use crate::include::v8_local_handle::{Local_Message, Local_Value};
use crate::include::v8_message::Message;
use crate::include::v8_primitive::String__Utf8Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::{lits, string};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, branch_hint, kJSArgcReceiverSlots};
use crate::src::common::message_template::message_template;
use crate::src::compiler::turboshaft::assembler::ConditionWithHint;
use crate::src::compiler::turboshaft::index::{ConstOrV_Smi_Tagged_Smi, V_Smi};
use crate::src::compiler::turboshaft::runtime_call_descriptors::runtime_ThrowTypeError_Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Code, DirectHandle_Object, handle_Smi};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::smi::Smi;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_string_ref_string_ref;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{make_unique_e651, unique_ptr_914f};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_ad9f, AssemblerOpInterface_ad9f_ControlFlowHelper_IfState,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::index::OptionalV_Object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_CallRuntimeTest, SuiteApiResolver_CallRuntimeTest,
};
use crate::test_::unittests::test_utils::{TestWithNativeContext, WithIsolateMixin_TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTest {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTest_vtable {
    pub destroy: unsafe fn(*mut CallRuntimeTest),
    pub delete: unsafe fn(*mut CallRuntimeTest),
    pub SetUp: unsafe fn(*mut CallRuntimeTest),
    pub TearDown: unsafe fn(*mut CallRuntimeTest),
    pub TestBody: unsafe fn(*mut CallRuntimeTest),
    pub Setup: unsafe fn(*mut CallRuntimeTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CallRuntimeTest_VTABLE: rt::Const<(rt::VTable<CallRuntimeTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallRuntimeTest_vtable {
        destroy: CallRuntimeTest::dtor,
        delete: |p0| unsafe {
            CallRuntimeTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CallRuntimeTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = &raw const CallRuntimeTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTest_OptionalArguments_Test {
    pub base: CallRuntimeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTest_OptionalArguments_Test_vtable {
    pub destroy: unsafe fn(*mut CallRuntimeTest_OptionalArguments_Test),
    pub delete: unsafe fn(*mut CallRuntimeTest_OptionalArguments_Test),
    pub SetUp: unsafe fn(*mut CallRuntimeTest_OptionalArguments_Test),
    pub TearDown: unsafe fn(*mut CallRuntimeTest_OptionalArguments_Test),
    pub TestBody: unsafe fn(*mut CallRuntimeTest_OptionalArguments_Test),
    pub Setup: unsafe fn(*mut CallRuntimeTest_OptionalArguments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CallRuntimeTest_OptionalArguments_Test_VTABLE: rt::Const<(
    rt::VTable<CallRuntimeTest_OptionalArguments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallRuntimeTest_OptionalArguments_Test_vtable {
        destroy: CallRuntimeTest_OptionalArguments_Test::dtor,
        delete: |p0| unsafe {
            CallRuntimeTest_OptionalArguments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: CallRuntimeTest_OptionalArguments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CallRuntimeTest_OptionalArguments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CallRuntimeTest::ctor(this as *mut CallRuntimeTest);
        *(this as *mut *const rt::Table) =
            &raw const CallRuntimeTest_OptionalArguments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_25d5c(
            test,
            this as *mut ReducerTest,
            2,
            &CallRuntimeTest_OptionalArguments_Test_TestBody_Lambda {
                isolate: TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            },
        );
        let _test = rt::guard(test);
        let code = TestInstance::CompileAsJSBuiltin(test);
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            DirectHandle_Code::new_Code(code),
            TestInstance::GetParameterCount(test).wrapping_sub(kJSArgcReceiverSlots),
        );
        // 0 Arguments
        {
            let argc =
                handle_Smi(Smi::FromInt(0), TestWithNativeContext::isolate(this as *const TestWithNativeContext));
            let output = FunctionTester::CheckThrowsReturnMessage(&raw mut ft, DirectHandle_Object::new_Smi(argc));
            let mut message = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut message,
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Local_Value::new_String_(Message::Get(Local_Message::op_arrow(&raw const output))),
            );
            let _message = rt::guard(&raw mut message);
            let _cmp: bool = {
                rt::temp!(t_1, string);
                rt::temp!(t_2, string);
                lits(t_1.p(), c"Uncaught TypeError: Error loading debugger".as_ptr(), 42);
                CmpEQImpl_string_ref_string_ref(t_1.live(), {
                    string::ctor_0(t_2.p(), String__Utf8Value::op_deref(&raw mut message), rt::zeroed!(allocator_i8));
                    t_2.live()
                })
            };
            rt::check!(_cmp, V8_Fatal, c"\"Uncaught TypeError: Error loading debugger\"s == std::string(*message)");
        }
        // 1 Argument
        {
            let argc =
                handle_Smi(Smi::FromInt(1), TestWithNativeContext::isolate(this as *const TestWithNativeContext));
            let output = FunctionTester::CheckThrowsReturnMessage(&raw mut ft, DirectHandle_Object::new_Smi(argc));
            let mut message = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut message,
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Local_Value::new_String_(Message::Get(Local_Message::op_arrow(&raw const output))),
            );
            let _message_2 = rt::guard(&raw mut message);
            let _cmp: bool = {
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                lits(t_3.p(), c"Uncaught TypeError: 42 is not a function".as_ptr(), 40);
                CmpEQImpl_string_ref_string_ref(t_3.live(), {
                    string::ctor_0(t_4.p(), String__Utf8Value::op_deref(&raw mut message), rt::zeroed!(allocator_i8));
                    t_4.live()
                })
            };
            rt::check!(_cmp, V8_Fatal, c"\"Uncaught TypeError: 42 is not a function\"s == std::string(*message)");
        }
        // 2 Arguments
        {
            let argc =
                handle_Smi(Smi::FromInt(2), TestWithNativeContext::isolate(this as *const TestWithNativeContext));
            let output = FunctionTester::CheckThrowsReturnMessage(&raw mut ft, DirectHandle_Object::new_Smi(argc));
            let mut message = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut message,
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Local_Value::new_String_(Message::Get(Local_Message::op_arrow(&raw const output))),
            );
            let _message_3 = rt::guard(&raw mut message);
            let _cmp: bool = {
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                lits(t_5.p(), c"Uncaught TypeError: Cannot use 'in' operator to search for '8' in 9".as_ptr(), 67);
                CmpEQImpl_string_ref_string_ref(t_5.live(), {
                    string::ctor_0(t_6.p(), String__Utf8Value::op_deref(&raw mut message), rt::zeroed!(allocator_i8));
                    t_6.live()
                })
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"\"Uncaught TypeError: Cannot use 'in' operator to search for '8' in 9\"s == std::string(*message)"
            );
        }
        // 3 Arguments
        {
            let argc =
                handle_Smi(Smi::FromInt(3), TestWithNativeContext::isolate(this as *const TestWithNativeContext));
            let output = FunctionTester::CheckThrowsReturnMessage(&raw mut ft, DirectHandle_Object::new_Smi(argc));
            let mut message = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(
                &raw mut message,
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Local_Value::new_String_(Message::Get(Local_Message::op_arrow(&raw const output))),
            );
            let _message_4 = rt::guard(&raw mut message);
            let _cmp: bool = {
                rt::temp!(t_7, string);
                rt::temp!(t_8, string);
                lits(
                    t_7.p(),
                    c"Uncaught TypeError: undefined was called on undefined, which is 1337 and not a function".as_ptr(),
                    87,
                );
                CmpEQImpl_string_ref_string_ref(t_7.live(), {
                    string::ctor_0(t_8.p(), String__Utf8Value::op_deref(&raw mut message), rt::zeroed!(allocator_i8));
                    t_8.live()
                })
            };
            rt::check!(_cmp, V8_Fatal, c"\"Uncaught TypeError: undefined was called on undefined, which is \" \"1337 and not a function\"s == std::string(*message)");
        }
    }
}

pub static CallRuntimeTest_OptionalArguments_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CallRuntimeTest_OptionalArguments_Test_test_info_() {
    *CallRuntimeTest_OptionalArguments_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_914f);
        string::ctor_0(t_1.p(), c"CallRuntimeTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OptionalArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/call-runtime-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            GetTypeId_CallRuntimeTest(),
            SuiteApiResolver_CallRuntimeTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/call-runtime-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver_CallRuntimeTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/call-runtime-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_914f::release({
                *t_4.p() = make_unique_e651();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CallRuntimeTest_OptionalArguments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallRuntimeTest::dtor(this as *mut CallRuntimeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTest_OptionalArguments_Test_TestBody_Lambda {
    pub isolate: *mut Isolate,
}

impl CallRuntimeTest_OptionalArguments_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let arg = V_Smi::Cast_Object(TestInstance::GetParameter_Object(Asm, 1));
        {
            let mut state = rt::room!(AssemblerOpInterface_ad9f_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_ad9f::ControlFlowHelper_EndIf(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_ad9f::ControlFlowHelper_BindIf(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_ad9f::SmiEqual(
                                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                                ConstOrV_Smi_Tagged_Smi::new_Smi(arg),
                                ConstOrV_Smi_Tagged_Smi::new(Smi::FromInt(0)),
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface_ad9f::CallRuntime_ThrowTypeError(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        TestInstance::context(Asm),
                        &runtime_ThrowTypeError_Arguments {
                            template_index: AssemblerOpInterface_ad9f::SmiConstant(
                                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                                Smi::FromEnum_MessageTemplate(message_template::kDebuggerLoading),
                            ),
                            arg0: OptionalV_Object::new(),
                            arg1: OptionalV_Object::new(),
                            arg2: OptionalV_Object::new(),
                        },
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_ad9f::ControlFlowHelper_BindElse(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    {
                        let mut state = rt::room!(AssemblerOpInterface_ad9f_ControlFlowHelper_IfState);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface_ad9f::ControlFlowHelper_EndIf(
                                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface_ad9f::ControlFlowHelper_BindIf(
                                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                                    ConditionWithHint::new(
                                        AssemblerOpInterface_ad9f::SmiEqual(
                                            &raw mut (*TestInstance::call(Asm))
                                                .base_VariableReducer_c677
                                                .base
                                                .base
                                                .base
                                                .base,
                                            ConstOrV_Smi_Tagged_Smi::new_Smi(arg),
                                            ConstOrV_Smi_Tagged_Smi::new(Smi::FromInt(1)),
                                        ),
                                        branch_hint::kNone,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterface_ad9f::CallRuntime_ThrowTypeError(
                                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                                    TestInstance::context(Asm),
                                    &runtime_ThrowTypeError_Arguments {
                                        template_index: AssemblerOpInterface_ad9f::SmiConstant(
                                            &raw mut (*TestInstance::call(Asm))
                                                .base_VariableReducer_c677
                                                .base
                                                .base
                                                .base
                                                .base,
                                            Smi::FromEnum_MessageTemplate(message_template::kNotCallable),
                                        ),
                                        arg0: OptionalV_Object::new_BigInt(
                                            AssemblerOpInterface_ad9f::HeapConstantNoHole_BigInt(
                                                &raw mut (*TestInstance::call(Asm))
                                                    .base_VariableReducer_c677
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                BigInt::FromInt64_Isolate((*this).isolate, 42, allocation_type::kYoung),
                                            ),
                                        ),
                                        arg1: OptionalV_Object::new(),
                                        arg2: OptionalV_Object::new(),
                                    },
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface_ad9f::ControlFlowHelper_BindElse(
                                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                {
                                    let mut state = rt::room!(AssemblerOpInterface_ad9f_ControlFlowHelper_IfState);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterface_ad9f::ControlFlowHelper_EndIf(
                                                &raw mut (*TestInstance::call(Asm))
                                                    .base_VariableReducer_c677
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                &raw mut state,
                                            );
                                        } else if iteration == 0 && {
                                            bound = AssemblerOpInterface_ad9f::ControlFlowHelper_BindIf(
                                                &raw mut (*TestInstance::call(Asm))
                                                    .base_VariableReducer_c677
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConditionWithHint::new(
                                                    AssemblerOpInterface_ad9f::SmiEqual(
                                                        &raw mut (*TestInstance::call(Asm))
                                                            .base_VariableReducer_c677
                                                            .base
                                                            .base
                                                            .base
                                                            .base,
                                                        ConstOrV_Smi_Tagged_Smi::new_Smi(arg),
                                                        ConstOrV_Smi_Tagged_Smi::new(Smi::FromInt(2)),
                                                    ),
                                                    branch_hint::kNone,
                                                ),
                                                &raw mut state,
                                            ) as i32;
                                            bound
                                        } != 0
                                        {
                                            AssemblerOpInterface_ad9f::CallRuntime_ThrowTypeError(
                                                &raw mut (*TestInstance::call(Asm))
                                                    .base_VariableReducer_c677
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                TestInstance::context(Asm),
                                                &runtime_ThrowTypeError_Arguments {
                                                    template_index: AssemblerOpInterface_ad9f::SmiConstant(
                                                        &raw mut (*TestInstance::call(Asm))
                                                            .base_VariableReducer_c677
                                                            .base
                                                            .base
                                                            .base
                                                            .base,
                                                        Smi::FromEnum_MessageTemplate(
                                                            message_template::kInvalidInOperatorUse,
                                                        ),
                                                    ),
                                                    arg0: OptionalV_Object::new_Smi(
                                                        AssemblerOpInterface_ad9f::SmiConstant(
                                                            &raw mut (*TestInstance::call(Asm))
                                                                .base_VariableReducer_c677
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            Smi::FromInt(8),
                                                        ),
                                                    ),
                                                    arg1: OptionalV_Object::new_BigInt(
                                                        AssemblerOpInterface_ad9f::HeapConstantNoHole_BigInt(
                                                            &raw mut (*TestInstance::call(Asm))
                                                                .base_VariableReducer_c677
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            BigInt::FromInt64_Isolate(
                                                                (*this).isolate,
                                                                9,
                                                                allocation_type::kYoung,
                                                            ),
                                                        ),
                                                    ),
                                                    arg2: OptionalV_Object::new(),
                                                },
                                            );
                                        } else if iteration == 1 && {
                                            bound = AssemblerOpInterface_ad9f::ControlFlowHelper_BindElse(
                                                &raw mut (*TestInstance::call(Asm))
                                                    .base_VariableReducer_c677
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                &raw mut state,
                                            ) as i32;
                                            bound
                                        } != 0
                                        {
                                            {
                                                let mut state =
                                                    rt::room!(AssemblerOpInterface_ad9f_ControlFlowHelper_IfState);
                                                let mut iteration: i32 = 0;
                                                let mut bound = false as i32;
                                                while iteration < 3 {
                                                    if iteration == 2 {
                                                        AssemblerOpInterface_ad9f::ControlFlowHelper_EndIf(
                                                            &raw mut (*TestInstance::call(Asm))
                                                                .base_VariableReducer_c677
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            &raw mut state,
                                                        );
                                                    } else if iteration == 0 && {
                                                        bound = AssemblerOpInterface_ad9f::ControlFlowHelper_BindIf(
                                                            &raw mut (*TestInstance::call(Asm))
                                                                .base_VariableReducer_c677
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            ConditionWithHint::new(
                                                                AssemblerOpInterface_ad9f::SmiEqual(
                                                                    &raw mut (*TestInstance::call(Asm))
                                                                        .base_VariableReducer_c677
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base,
                                                                    ConstOrV_Smi_Tagged_Smi::new_Smi(arg),
                                                                    ConstOrV_Smi_Tagged_Smi::new(Smi::FromInt(3)),
                                                                ),
                                                                branch_hint::kNone,
                                                            ),
                                                            &raw mut state,
                                                        )
                                                            as i32;
                                                        bound
                                                    } != 0
                                                    {
                                                        let undefined =
                                                            AssemblerOpInterface_ad9f::HeapConstantNoHole_Undefined(
                                                                &raw mut (*TestInstance::call(Asm))
                                                                    .base_VariableReducer_c677
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base,
                                                                FactoryBase_Factory::undefined_value(
                                                                    TestInstance::factory(Asm)
                                                                        as *mut FactoryBase_Factory,
                                                                ),
                                                            );
                                                        AssemblerOpInterface_ad9f::CallRuntime_ThrowTypeError(
                                                            &raw mut (*TestInstance::call(Asm))
                                                                .base_VariableReducer_c677
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            TestInstance::context(Asm),
                                                            &runtime_ThrowTypeError_Arguments {
                                                                template_index: AssemblerOpInterface_ad9f::SmiConstant(
                                                                    &raw mut (*TestInstance::call(Asm))
                                                                        .base_VariableReducer_c677
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base,
                                                                    Smi::FromEnum_MessageTemplate(
                                                                        message_template::kTargetNonFunction,
                                                                    ),
                                                                ),
                                                                arg0: OptionalV_Object::new_Undefined(undefined),
                                                                arg1: OptionalV_Object::new_Undefined(undefined),
                                                                arg2: OptionalV_Object::new_Smi(
                                                                    AssemblerOpInterface_ad9f::SmiConstant(
                                                                        &raw mut (*TestInstance::call(Asm))
                                                                            .base_VariableReducer_c677
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base,
                                                                        Smi::FromInt(1337),
                                                                    ),
                                                                ),
                                                            },
                                                        );
                                                    }
                                                    if bound != 0 {
                                                        AssemblerOpInterface_ad9f::ControlFlowHelper_FinishIfBlock(
                                                            &raw mut (*TestInstance::call(Asm))
                                                                .base_VariableReducer_c677
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            &raw mut state,
                                                        );
                                                    }
                                                    bound = false as i32;
                                                    iteration = iteration.wrapping_add(1);
                                                }
                                            }
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterface_ad9f::ControlFlowHelper_FinishIfBlock(
                                                &raw mut (*TestInstance::call(Asm))
                                                    .base_VariableReducer_c677
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                &raw mut state,
                                            );
                                        }
                                        bound = false as i32;
                                        iteration = iteration.wrapping_add(1);
                                    }
                                }
                            }
                            if bound != 0 {
                                AssemblerOpInterface_ad9f::ControlFlowHelper_FinishIfBlock(
                                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface_ad9f::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        AssemblerOpInterface_ad9f::Unreachable(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
        );
    }
}
