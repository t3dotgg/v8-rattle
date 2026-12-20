// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/call-runtime-unittest.cc

use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_primitive::Utf8Value;
use crate::include::v8_value::Value;
use crate::lib::memory::{UniquePtrCallRuntimeTestOptionalArgumentsTest, allocator, make_unique};
use crate::lib::string::{lits, string};
use crate::src::base::logging::v8_fatal;
use crate::src::common::globals::{AllocationType, BranchHint, kJSArgcReceiverSlots};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceVariableReducer, ConditionWithHint, ControlFlowHelperIfStateVariableReducer,
};
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, OptionalV, V};
use crate::src::compiler::turboshaft::runtime_call_descriptors::{ThrowTypeError, ThrowTypeErrorArguments};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::code::Code;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{Call, ReducerTest, TestInstance};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_call_runtime_test;
use crate::test_::unittests::test_utils::{CountersMode, TestWithNativeContext, TestWithPlatform, WithIsolateMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTest {
    pub base: ReducerTest,
}

impl CallRuntimeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(CALL_RUNTIME_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTestVtable {
    pub destroy: unsafe fn(*mut CallRuntimeTest),
    pub delete: unsafe fn(*mut CallRuntimeTest),
    pub set_up: unsafe fn(*mut CallRuntimeTest),
    pub tear_down: unsafe fn(*mut CallRuntimeTest),
    pub test_body: unsafe fn(*mut CallRuntimeTest),
    pub setup: unsafe fn(*mut CallRuntimeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CALL_RUNTIME_TEST_VTABLE: rt::Const<(rt::VTable<CallRuntimeTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallRuntimeTestVtable {
        destroy: CallRuntimeTest::destroy,
        delete: |p0| unsafe {
            CallRuntimeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTestOptionalArgumentsTest {
    pub base: CallRuntimeTest,
}

impl CallRuntimeTestOptionalArgumentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<CallRuntimeTestOptionalArgumentsTestTestBodyClosure>(
                this as *mut ReducerTest,
                2,
                &CallRuntimeTestOptionalArgumentsTestTestBodyClosure {
                    isolate: TestWithNativeContext::isolate(this as *const TestWithNativeContext)
                }
            )
        );
        let code = TestInstance::compile_as_js_builtin(test);
        rt::local!(
            ft = FunctionTester::construct_with_code(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                DirectHandle::<Code>::from_handle(code),
                TestInstance::get_parameter_count(test).wrapping_sub(kJSArgcReceiverSlots)
            )
        );
        // 0 Arguments
        {
            let argc = handle::<TaggedSmi, Smi>(
                Smi::from_int(0),
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            );
            let output = FunctionTester::check_throws_return_message(ft, DirectHandle::<Object>::from_handle_smi(argc));
            rt::object!(
                message = Utf8Value::construct(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>
                    ),
                    Local::<Value>::from_local(Message::get(Local::<Message>::arrow(&raw const output)))
                )
            );
            let _cmp: bool = {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                lits(t.p(), c"Uncaught TypeError: Error loading debugger".as_ptr(), 42);
                cmp_eq_impl_string_2(t.live(), {
                    *t_2.p() = string::with_s(Utf8Value::deref_mut(message), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
            };
            rt::check!(_cmp, v8_fatal, c"\"Uncaught TypeError: Error loading debugger\"s == std::string(*message)");
        }
        // 1 Argument
        {
            let argc = handle::<TaggedSmi, Smi>(
                Smi::from_int(1),
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            );
            let output = FunctionTester::check_throws_return_message(ft, DirectHandle::<Object>::from_handle_smi(argc));
            rt::object!(
                message = Utf8Value::construct(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>
                    ),
                    Local::<Value>::from_local(Message::get(Local::<Message>::arrow(&raw const output)))
                )
            );
            let _cmp: bool = {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                lits(t.p(), c"Uncaught TypeError: 42 is not a function".as_ptr(), 40);
                cmp_eq_impl_string_2(t.live(), {
                    *t_2.p() = string::with_s(Utf8Value::deref_mut(message), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
            };
            rt::check!(_cmp, v8_fatal, c"\"Uncaught TypeError: 42 is not a function\"s == std::string(*message)");
        }
        // 2 Arguments
        {
            let argc = handle::<TaggedSmi, Smi>(
                Smi::from_int(2),
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            );
            let output = FunctionTester::check_throws_return_message(ft, DirectHandle::<Object>::from_handle_smi(argc));
            rt::object!(
                message = Utf8Value::construct(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>
                    ),
                    Local::<Value>::from_local(Message::get(Local::<Message>::arrow(&raw const output)))
                )
            );
            let _cmp: bool = {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                lits(t.p(), c"Uncaught TypeError: Cannot use 'in' operator to search for '8' in 9".as_ptr(), 67);
                cmp_eq_impl_string_2(t.live(), {
                    *t_2.p() = string::with_s(Utf8Value::deref_mut(message), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"\"Uncaught TypeError: Cannot use 'in' operator to search for '8' in 9\"s == std::string(*message)"
            );
        }
        // 3 Arguments
        {
            let argc = handle::<TaggedSmi, Smi>(
                Smi::from_int(3),
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            );
            let output = FunctionTester::check_throws_return_message(ft, DirectHandle::<Object>::from_handle_smi(argc));
            rt::object!(
                message = Utf8Value::construct(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>
                    ),
                    Local::<Value>::from_local(Message::get(Local::<Message>::arrow(&raw const output)))
                )
            );
            let _cmp: bool = {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                lits(
                    t.p(),
                    c"Uncaught TypeError: undefined was called on undefined, which is 1337 and not a function".as_ptr(),
                    87,
                );
                cmp_eq_impl_string_2(t.live(), {
                    *t_2.p() = string::with_s(Utf8Value::deref_mut(message), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
            };
            rt::check!(_cmp, v8_fatal, c"\"Uncaught TypeError: undefined was called on undefined, which is \" \"1337 and not a function\"s == std::string(*message)");
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CallRuntimeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"OptionalArguments".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft/call-runtime-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 20)).0, get_type_id_call_runtime_test(), SuiteApiResolver::<CallRuntimeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/call-runtime-unittest.cc".as_ptr(), 20), SuiteApiResolver::<CallRuntimeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/call-runtime-unittest.cc".as_ptr(), 20), UniquePtrCallRuntimeTestOptionalArgumentsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CallRuntimeTestOptionalArgumentsTest>, UniquePtrCallRuntimeTestOptionalArgumentsTest>(TestFactoryImpl::<CallRuntimeTestOptionalArgumentsTest>::new_call_runtime_test_optional_arguments_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTestOptionalArgumentsTestTestBodyClosure {
    pub isolate: *mut Isolate,
}

impl CallRuntimeTestOptionalArgumentsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let arg = V::<Smi>::cast::<Object>(TestInstance::get_parameter::<Object>(asm, 1));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceVariableReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceVariableReducer::smi_equal(
                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                ConstOrV::<Smi, TaggedSmi>::from_v(arg),
                                ConstOrV::<Smi, TaggedSmi>::new(Smi::from_int(0)),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterfaceVariableReducer::call_runtime::<
                        ThrowTypeErrorArguments,
                        Any,
                        { ThrowTypeError::FUNCTION as i32 },
                        ThrowTypeError,
                    >(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        TestInstance::context(asm),
                        &ThrowTypeErrorArguments {
                            template_index: AssemblerOpInterfaceVariableReducer::smi_constant_3(
                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                Smi::from_enum_message_template(MessageTemplate::DebuggerLoading),
                            ),
                            arg0: OptionalV::<Object>::new(),
                            arg1: OptionalV::<Object>::new(),
                            arg2: OptionalV::<Object>::new(),
                        },
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceVariableReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceVariableReducer::smi_equal(
                                            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                            ConstOrV::<Smi, TaggedSmi>::from_v(arg),
                                            ConstOrV::<Smi, TaggedSmi>::new(Smi::from_int(1)),
                                        ),
                                        BranchHint::None,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceVariableReducer::call_runtime::<
                                    ThrowTypeErrorArguments,
                                    Any,
                                    { ThrowTypeError::FUNCTION as i32 },
                                    ThrowTypeError,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    TestInstance::context(asm),
                                    &ThrowTypeErrorArguments {
                                        template_index: AssemblerOpInterfaceVariableReducer::smi_constant_3(
                                            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                            Smi::from_enum_message_template(MessageTemplate::NotCallable),
                                        ),
                                        arg0: OptionalV::<Object>::from_v_bigint(
                                            AssemblerOpInterfaceVariableReducer::heap_constant_no_hole::<BigInt>(
                                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                                BigInt::from_int64::<Isolate, Factory>(
                                                    (*this).isolate,
                                                    42,
                                                    AllocationType::Young,
                                                ),
                                            ),
                                        ),
                                        arg1: OptionalV::<Object>::new(),
                                        arg2: OptionalV::<Object>::new(),
                                    },
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceVariableReducer::control_flow_helper_end_if(
                                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                                &raw mut state,
                                            );
                                        } else if iteration == 0 && {
                                            bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_if(
                                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                                ConditionWithHint::new(
                                                    AssemblerOpInterfaceVariableReducer::smi_equal(
                                                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                                        ConstOrV::<Smi, TaggedSmi>::from_v(arg),
                                                        ConstOrV::<Smi, TaggedSmi>::new(Smi::from_int(2)),
                                                    ),
                                                    BranchHint::None,
                                                ),
                                                &raw mut state,
                                            ) as i32;
                                            bound
                                        } != 0
                                        {
                                            AssemblerOpInterfaceVariableReducer::call_runtime::<
                                                ThrowTypeErrorArguments,
                                                Any,
                                                { ThrowTypeError::FUNCTION as i32 },
                                                ThrowTypeError,
                                            >(
                                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                                TestInstance::context(asm),
                                                &ThrowTypeErrorArguments {
                                                    template_index: AssemblerOpInterfaceVariableReducer::smi_constant_3(
                                                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                                        Smi::from_enum_message_template(
                                                            MessageTemplate::InvalidInOperatorUse,
                                                        ),
                                                    ),
                                                    arg0: OptionalV::<Object>::from_v_smi(
                                                        AssemblerOpInterfaceVariableReducer::smi_constant_3(
                                                            rt::base_after::<AssemblerData, _, _>(TestInstance::call(
                                                                asm,
                                                            )),
                                                            Smi::from_int(8),
                                                        ),
                                                    ),
                                                    arg1: OptionalV::<Object>::from_v_bigint(
                                                        AssemblerOpInterfaceVariableReducer::heap_constant_no_hole::<
                                                            BigInt,
                                                        >(
                                                            rt::base_after::<AssemblerData, _, _>(TestInstance::call(
                                                                asm,
                                                            )),
                                                            BigInt::from_int64::<Isolate, Factory>(
                                                                (*this).isolate,
                                                                9,
                                                                AllocationType::Young,
                                                            ),
                                                        ),
                                                    ),
                                                    arg2: OptionalV::<Object>::new(),
                                                },
                                            );
                                        } else if iteration == 1 && {
                                            bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_else(
                                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                                &raw mut state,
                                            ) as i32;
                                            bound
                                        } != 0
                                        {
                                            {
                                                let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
                                                let mut iteration: i32 = 0;
                                                let mut bound = false as i32;
                                                while iteration < 3 {
                                                    if iteration == 2 {
                                                        AssemblerOpInterfaceVariableReducer::control_flow_helper_end_if(
                                                            rt::base_after::<AssemblerData, _, _>(TestInstance::call(
                                                                asm,
                                                            )),
                                                            &raw mut state,
                                                        );
                                                    } else if iteration == 0
                                                        && {
                                                            bound = AssemblerOpInterfaceVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), ConditionWithHint::new(AssemblerOpInterfaceVariableReducer::smi_equal(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), ConstOrV::<Smi, TaggedSmi>::from_v(arg), ConstOrV::<Smi, TaggedSmi>::new(Smi::from_int(3))), BranchHint::None), &raw mut state) as i32;
                                                            bound
                                                        } != 0
                                                    {
                                                        let undefined =
                                                            AssemblerOpInterfaceVariableReducer::heap_constant_no_hole::<
                                                                Undefined,
                                                            >(
                                                                rt::base_after::<AssemblerData, _, _>(
                                                                    TestInstance::call(asm),
                                                                ),
                                                                FactoryBase::<Factory>::undefined_value(
                                                                    TestInstance::factory(asm)
                                                                        as *mut FactoryBase<Factory>,
                                                                ),
                                                            );
                                                        AssemblerOpInterfaceVariableReducer::call_runtime::<
                                                            ThrowTypeErrorArguments,
                                                            Any,
                                                            { ThrowTypeError::FUNCTION as i32 },
                                                            ThrowTypeError,
                                                        >(
                                                            rt::base_after::<AssemblerData, _, _>(TestInstance::call(
                                                                asm,
                                                            )),
                                                            TestInstance::context(asm),
                                                            &ThrowTypeErrorArguments {
                                                                template_index:
                                                                    AssemblerOpInterfaceVariableReducer::smi_constant_3(
                                                                        rt::base_after::<AssemblerData, _, _>(
                                                                            TestInstance::call(asm),
                                                                        ),
                                                                        Smi::from_enum_message_template(
                                                                            MessageTemplate::TargetNonFunction,
                                                                        ),
                                                                    ),
                                                                arg0: OptionalV::<Object>::from_v_undefined(undefined),
                                                                arg1: OptionalV::<Object>::from_v_undefined(undefined),
                                                                arg2: OptionalV::<Object>::from_v_smi(
                                                                    AssemblerOpInterfaceVariableReducer::smi_constant_3(
                                                                        rt::base_after::<AssemblerData, _, _>(
                                                                            TestInstance::call(asm),
                                                                        ),
                                                                        Smi::from_int(1337),
                                                                    ),
                                                                ),
                                                            },
                                                        );
                                                    }
                                                    if bound != 0 {
                                                        AssemblerOpInterfaceVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)), &raw mut state);
                                                    }
                                                    bound = false as i32;
                                                    iteration += 1;
                                                }
                                            }
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceVariableReducer::control_flow_helper_finish_if_block(
                                                rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                                &raw mut state,
                                            );
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceVariableReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterfaceVariableReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        AssemblerOpInterfaceVariableReducer::unreachable_2(rt::base_after::<AssemblerData, _, _>(TestInstance::call(
            asm,
        )));
    }
}

impl CallRuntimeTestOptionalArgumentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CallRuntimeTest::construct(this as *mut CallRuntimeTest);
        *(this as *mut *const rt::Table) = rt::table!(CALL_RUNTIME_TEST_OPTIONAL_ARGUMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallRuntimeTest::destroy(this as *mut CallRuntimeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTestOptionalArgumentsTestVtable {
    pub destroy: unsafe fn(*mut CallRuntimeTestOptionalArgumentsTest),
    pub delete: unsafe fn(*mut CallRuntimeTestOptionalArgumentsTest),
    pub set_up: unsafe fn(*mut CallRuntimeTestOptionalArgumentsTest),
    pub tear_down: unsafe fn(*mut CallRuntimeTestOptionalArgumentsTest),
    pub test_body: unsafe fn(*mut CallRuntimeTestOptionalArgumentsTest),
    pub setup: unsafe fn(*mut CallRuntimeTestOptionalArgumentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CALL_RUNTIME_TEST_OPTIONAL_ARGUMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<CallRuntimeTestOptionalArgumentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallRuntimeTestOptionalArgumentsTestVtable {
        destroy: CallRuntimeTestOptionalArgumentsTest::destroy,
        delete: |p0| unsafe {
            CallRuntimeTestOptionalArgumentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: CallRuntimeTestOptionalArgumentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(CallRuntimeTestOptionalArgumentsTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);
