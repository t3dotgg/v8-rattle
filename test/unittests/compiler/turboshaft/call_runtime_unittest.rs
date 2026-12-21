// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/call-runtime-unittest.cc

use std::ptr;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::Utf8Value;
use crate::lib::memory::{UniquePtrCallRuntimeTestOptionalArgumentsTest, allocator, make_unique};
use crate::lib::optional::optional_3;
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
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_call_runtime_test;
use crate::test_::unittests::test_utils::{CountersMode, TestWithNativeContext, TestWithPlatform, WithIsolateMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTest {
    pub base: ReducerTest,
}

rt::derives!(CallRuntimeTest, base: ReducerTest);

impl CallRuntimeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CALL_RUNTIME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CallRuntimeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTestOptionalArgumentsTest {
    pub base: CallRuntimeTest,
}

rt::derives!(CallRuntimeTestOptionalArgumentsTest, base: CallRuntimeTest);

impl CallRuntimeTestOptionalArgumentsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<CallRuntimeTestOptionalArgumentsTestTestBodyClosure>(
                2,
                Ptr::to(&mut CallRuntimeTestOptionalArgumentsTestTestBodyClosure {
                    isolate: TestWithNativeContext::isolate(self)
                })
            )
        );
        let code = test.compile_as_js_builtin();
        rt::local!(
            ft = FunctionTester::construct_with_code(
                TestWithNativeContext::isolate(self),
                DirectHandle::from_handle(code),
                test.get_parameter_count().wrapping_sub(kJSArgcReceiverSlots)
            )
        );
        // 0 Arguments
        {
            let argc = handle::<_, Handle<Smi>>(Smi::from_int(0), TestWithNativeContext::isolate(self));
            let output = ft.check_throws_return_message(DirectHandle::from_handle_smi(argc));
            rt::object!(
                message = Utf8Value::construct(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                    Local::from_local(output.get())
                )
            );
            let _cmp: bool = {
                rt::object!(string, t = lits(c"Uncaught TypeError: Error loading debugger".p(), 42));
                rt::scoped!(string, t_2 = string::with_value((*message).deref_mut(), rt::zeroed!(allocator<i8>)));
                cmp_eq_impl_string_2(t, t_2.p())
            };
            rt::check!(_cmp, v8_fatal, c"\"Uncaught TypeError: Error loading debugger\"s == std::string(*message)");
        }
        // 1 Argument
        {
            let argc = handle::<_, Handle<Smi>>(Smi::from_int(1), TestWithNativeContext::isolate(self));
            let output = ft.check_throws_return_message(DirectHandle::from_handle_smi(argc));
            rt::object!(
                message = Utf8Value::construct(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                    Local::from_local(output.get())
                )
            );
            let _cmp: bool = {
                rt::object!(string, t = lits(c"Uncaught TypeError: 42 is not a function".p(), 40));
                rt::scoped!(string, t_2 = string::with_value((*message).deref_mut(), rt::zeroed!(allocator<i8>)));
                cmp_eq_impl_string_2(t, t_2.p())
            };
            rt::check!(_cmp, v8_fatal, c"\"Uncaught TypeError: 42 is not a function\"s == std::string(*message)");
        }
        // 2 Arguments
        {
            let argc = handle::<_, Handle<Smi>>(Smi::from_int(2), TestWithNativeContext::isolate(self));
            let output = ft.check_throws_return_message(DirectHandle::from_handle_smi(argc));
            rt::object!(
                message = Utf8Value::construct(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                    Local::from_local(output.get())
                )
            );
            let _cmp: bool = {
                rt::object!(
                    string,
                    t = lits(c"Uncaught TypeError: Cannot use 'in' operator to search for '8' in 9".p(), 67)
                );
                rt::scoped!(string, t_2 = string::with_value((*message).deref_mut(), rt::zeroed!(allocator<i8>)));
                cmp_eq_impl_string_2(t, t_2.p())
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"\"Uncaught TypeError: Cannot use 'in' operator to search for '8' in 9\"s == std::string(*message)"
            );
        }
        // 3 Arguments
        let argc = handle::<_, Handle<Smi>>(Smi::from_int(3), TestWithNativeContext::isolate(self));
        let output = ft.check_throws_return_message(DirectHandle::from_handle_smi(argc));
        rt::object!(
            message = Utf8Value::construct(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                Local::from_local(output.get())
            )
        );
        let _cmp: bool = {
            rt::object!(
                string,
                t = lits(
                    c"Uncaught TypeError: undefined was called on undefined, which is 1337 and not a function".p(),
                    87
                )
            );
            rt::scoped!(string, t_2 = string::with_value((*message).deref_mut(), rt::zeroed!(allocator<i8>)));
            cmp_eq_impl_string_2(t, t_2.p())
        };
        rt::check!(_cmp, v8_fatal, c"\"Uncaught TypeError: undefined was called on undefined, which is \" \"1337 and not a function\"s == std::string(*message)");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CallRuntimeTest".p(), rt::zeroed!(allocator<i8>))).0), c"OptionalArguments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/call-runtime-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 20)).0), get_type_id_call_runtime_test(), SuiteApiResolver::<CallRuntimeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/call-runtime-unittest.cc".p(), 20), SuiteApiResolver::<CallRuntimeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/call-runtime-unittest.cc".p(), 20), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCallRuntimeTestOptionalArgumentsTest>(TestFactoryImpl::<CallRuntimeTestOptionalArgumentsTest>::new_call_runtime_test_optional_arguments_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeTestOptionalArgumentsTestTestBodyClosure {
    pub isolate: Ptr<Isolate>,
}

impl CallRuntimeTestOptionalArgumentsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let arg = V::<Smi>::cast(asm.get_parameter::<Object>(1));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).smi_equal(
                            ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::from_v(arg),
                            ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::new(Smi::from_int(0)),
                        ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .call_runtime::<ThrowTypeError, _, Any, 0, false, ()>(
                        asm.context(),
                        Ptr::to(&mut ThrowTypeErrorArguments {
                            template_index: rt::base_after!(
                                asm.call(),
                                AssemblerData,
                                AssemblerOpInterfaceVariableReducer
                            )
                            .smi_constant(Smi::from_enum_message_template(MessageTemplate::DebuggerLoading)),
                            arg0: OptionalV::new(),
                            arg1: OptionalV::new(),
                            arg2: OptionalV::new(),
                        }),
                    );
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_else(state.p())
            {
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
                    if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                    .smi_equal(
                                        ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::from_v(arg),
                                        ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::new(Smi::from_int(1)),
                                    ),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .call_runtime::<ThrowTypeError, _, Any, 0, false, ()>(
                                asm.context(),
                                Ptr::to(&mut ThrowTypeErrorArguments {
                                    template_index: rt::base_after!(
                                        asm.call(),
                                        AssemblerData,
                                        AssemblerOpInterfaceVariableReducer
                                    )
                                    .smi_constant(Smi::from_enum_message_template(MessageTemplate::NotCallable)),
                                    arg0: OptionalV::<Object>::from_v_bigint(
                                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                            .heap_constant_no_hole(BigInt::from_int64_isolate(
                                                self.isolate,
                                                42,
                                                AllocationType::Young,
                                            )),
                                    ),
                                    arg1: OptionalV::new(),
                                    arg2: OptionalV::new(),
                                }),
                            );
                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
                            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                            .smi_equal(
                                                ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::from_v(arg),
                                                ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::new(Smi::from_int(
                                                    2,
                                                )),
                                            ),
                                        BranchHint::None,
                                    ),
                                    state.p(),
                                )
                            {
                                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                    .call_runtime::<ThrowTypeError, _, Any, 0, false, ()>(
                                    asm.context(),
                                    Ptr::to(&mut ThrowTypeErrorArguments {
                                        template_index: rt::base_after!(
                                            asm.call(),
                                            AssemblerData,
                                            AssemblerOpInterfaceVariableReducer
                                        )
                                        .smi_constant(
                                            Smi::from_enum_message_template(MessageTemplate::InvalidInOperatorUse),
                                        ),
                                        arg0: OptionalV::<Object>::from_v_smi(
                                            rt::base_after!(
                                                asm.call(),
                                                AssemblerData,
                                                AssemblerOpInterfaceVariableReducer
                                            )
                                            .smi_constant(Smi::from_int(8)),
                                        ),
                                        arg1: OptionalV::<Object>::from_v_bigint(
                                            rt::base_after!(
                                                asm.call(),
                                                AssemblerData,
                                                AssemblerOpInterfaceVariableReducer
                                            )
                                            .heap_constant_no_hole(
                                                BigInt::from_int64_isolate(self.isolate, 9, AllocationType::Young),
                                            ),
                                        ),
                                        arg2: OptionalV::new(),
                                    }),
                                );
                                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .control_flow_helper_bind_else(state.p())
                            {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
                                    if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                        .control_flow_helper_bind_if(
                                            ConditionWithHint::new(
                                                rt::base_after!(
                                                    asm.call(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceVariableReducer
                                                )
                                                .smi_equal(
                                                    ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::from_v(arg),
                                                    ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::new(
                                                        Smi::from_int(3),
                                                    ),
                                                ),
                                                BranchHint::None,
                                            ),
                                            state.p(),
                                        )
                                    {
                                        let undefined = rt::base_after!(
                                            asm.call(),
                                            AssemblerData,
                                            AssemblerOpInterfaceVariableReducer
                                        )
                                        .heap_constant_no_hole(asm.factory().undefined_value());
                                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                            .call_runtime::<ThrowTypeError, _, Any, 0, false, ()>(
                                                asm.context(),
                                                Ptr::to(&mut ThrowTypeErrorArguments {
                                                    template_index: rt::base_after!(
                                                        asm.call(),
                                                        AssemblerData,
                                                        AssemblerOpInterfaceVariableReducer
                                                    )
                                                    .smi_constant(Smi::from_enum_message_template(
                                                        MessageTemplate::TargetNonFunction,
                                                    )),
                                                    arg0: OptionalV::<Object>::from_v_undefined(undefined),
                                                    arg1: OptionalV::<Object>::from_v_undefined(undefined),
                                                    arg2: OptionalV::<Object>::from_v_smi(
                                                        rt::base_after!(
                                                            asm.call(),
                                                            AssemblerData,
                                                            AssemblerOpInterfaceVariableReducer
                                                        )
                                                        .smi_constant(Smi::from_int(1337)),
                                                    ),
                                                }),
                                            );
                                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                            .control_flow_helper_finish_if_block(state.p());
                                    }
                                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                        .control_flow_helper_end_if(state.p());
                                }
                                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .control_flow_helper_end_if(state.p());
                }
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_if(state.p());
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).unreachable();
    }
}

impl CallRuntimeTestOptionalArgumentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CallRuntimeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CALL_RUNTIME_TEST_OPTIONAL_ARGUMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallRuntimeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CallRuntimeTestOptionalArgumentsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
