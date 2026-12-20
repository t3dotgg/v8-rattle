// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc

use crate::experimental::redline::core_::tunable;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_primitive::{NewStringType, Number, String};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function, function_67};
use crate::lib::memory::{
    UniquePtrCallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest,
    UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest,
    UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest,
    UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest,
    UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserver, NodeObserverObservation, ObservableNodeState};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::copies::base::logging::cmp_eq_impl_ir_opcode_value;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::node_observer_tester::{ModificationObserver, ObserveNodeScope};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_calls_with_array_like_or_spread_test;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CallsWithArrayLikeOrSpreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn compile_run_with_node_observer(
        this: *mut Self,
        js_code: *const basic_string<i8>,
        expected_result: i32,
        initial_call_opcode: IrOpcodeValue,
        updated_call_opcode1: IrOpcodeValue,
        updated_call_opcode2: IrOpcodeValue,
    ) {
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        rt::object!(
            turbo_optimize_apply = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).turbo_optimize_apply, true)
        );
        // Note: Make sure to not capture stack locations (e.g. `this`) here since
        // these lambdas are executed on another thread.
        rt::local!(apply_call_observer, ModificationObserver);
        {
            rt::temp!(t, function<*const __policy_storage, *const Node>);
            rt::temp!(t_2, function_67);
            function::<*const __policy_storage, *const Node>::construct::<
                CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure,
            >(
                t.p(), CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure { initial_call_opcode }
            );
            ModificationObserver::construct(apply_call_observer, t.live(), {
                function_67::construct::<CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2>(
                    t_2.p(),
                    CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2 {
                        updated_call_opcode1,
                        updated_call_opcode2,
                    },
                );
                t_2.live()
            });
        }
        let _apply_call_observer = rt::guard(apply_call_observer);
        {
            let _scope = rt::scoped(ObserveNodeScope::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), apply_call_observer as *mut NodeObserver));
            let result_value = WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                <basic_string<i8>>::c_str(js_code),
            );
            check!(Value::is_number(Local::<Value>::arrow(&raw const result_value)), c"result_value->IsNumber()");
            let result = Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const result_value),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
            check_eq!(result, expected_result, c"result == expected_result");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure {
    pub initial_call_opcode: IrOpcodeValue,
}

impl CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) {
        let _cmp = cmp_eq_impl_ir_opcode_value((*this).initial_call_opcode, Node::opcode(node));
        rt::check!(_cmp, v8_fatal, c"initial_call_opcode == node->opcode()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2 {
    pub updated_call_opcode1: IrOpcodeValue,
    pub updated_call_opcode2: IrOpcodeValue,
}

impl CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        if (*this).updated_call_opcode1 == Node::opcode(node) {
            NodeObserverObservation::Continue
        } else {
            check!((*this).updated_call_opcode2 == Node::opcode(node), c"updated_call_opcode2 == node->opcode()");
            NodeObserverObservation::Stop
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestVtable {
    pub destroy: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest),
    pub delete: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest),
    pub set_up: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest),
    pub tear_down: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest),
    pub test_body: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest),
    pub setup: unsafe fn(*mut CallsWithArrayLikeOrSpreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_VTABLE: rt::Const<(rt::VTable<CallsWithArrayLikeOrSpreadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallsWithArrayLikeOrSpreadTestVtable {
            destroy: CallsWithArrayLikeOrSpreadTest::destroy,
            delete: |p0| unsafe {
                CallsWithArrayLikeOrSpreadTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Call<*const Node, ()> for CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *const Node) {
        CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure::call(this, node)
    }
}

impl tunable::Call<*const Node, *const ObservableNodeState, NodeObserverObservation>
    for CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        CallsWithArrayLikeOrSpreadTestCompileRunWithNodeObserverClosure_2::call(this, node, old_state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

impl CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"function sum_js3(a, b, c) { return a + b + c; }function foo(x, y, z) {  return %ObserveNode(sum_js3.apply(null, [x, y, z]));}%PrepareFunctionForOptimization(sum_js3);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43);".as_ptr(), rt::zeroed!(allocator<i8>));
            CallsWithArrayLikeOrSpreadTest::compile_run_with_node_observer(
                this as *mut CallsWithArrayLikeOrSpreadTest,
                t.live(),
                126,
                IrOpcodeValue::JSCall,
                /* not JSCallWithArrayLike */ IrOpcodeValue::JSCall,
                IrOpcodeValue::Phi,
            );
        } // js_call => Phi when the call is inlined.
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CallsWithArrayLikeOrSpreadTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReduceJSCallWithArrayLike".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            get_type_id_calls_with_array_like_or_spread_test(),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                58,
            ),
            UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest>>(TestFactoryImplVtable::<CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest>::new_calls_with_array_like_or_spread_test_reduce_js_call_with_array_like_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::construct(this as *mut CallsWithArrayLikeOrSpreadTest);
        *(this as *mut *const rt::Table) =
            &raw const CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CALL_WITH_ARRAY_LIKE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::destroy(this as *mut CallsWithArrayLikeOrSpreadTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTestVtable {
    pub destroy: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest),
    pub delete: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest),
    pub set_up: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest),
    pub tear_down: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest),
    pub test_body: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest),
    pub setup: unsafe fn(
        *mut CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CALL_WITH_ARRAY_LIKE_TEST_VTABLE: rt::Const<(
    rt::VTable<CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTestVtable {
        destroy: CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest::destroy,
        delete: |p0| unsafe {
            CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

impl CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"function sum_js3(a, b, c) { return a + b + c; }function foo(x, y, z) {  const numbers = [x, y, z];  return %ObserveNode(sum_js3(...numbers));}%PrepareFunctionForOptimization(sum_js3);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43)".as_ptr(), rt::zeroed!(allocator<i8>));
            CallsWithArrayLikeOrSpreadTest::compile_run_with_node_observer(
                this as *mut CallsWithArrayLikeOrSpreadTest,
                t.live(),
                126,
                IrOpcodeValue::JSCallWithSpread,
                /* not JSCallWithSpread */ IrOpcodeValue::JSCall,
                IrOpcodeValue::Phi,
            );
        }
    }
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CALL_WITH_SPREAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_calls_with_array_like_or_spread_test_reduce_js_call_with_spread_test_test_info() {
    *CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CALL_WITH_SPREAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CallsWithArrayLikeOrSpreadTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReduceJSCallWithSpread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            get_type_id_calls_with_array_like_or_spread_test(),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                74,
            ),
            UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest>>(TestFactoryImplVtable::<CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest>::new_calls_with_array_like_or_spread_test_reduce_js_call_with_spread_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::construct(this as *mut CallsWithArrayLikeOrSpreadTest);
        *(this as *mut *const rt::Table) =
            &raw const CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CALL_WITH_SPREAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::destroy(this as *mut CallsWithArrayLikeOrSpreadTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTestVtable {
    pub destroy: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest),
    pub delete: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest),
    pub set_up: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest),
    pub tear_down: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest),
    pub test_body: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest),
    pub setup:
        unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CALL_WITH_SPREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTestVtable {
        destroy: CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest::destroy,
        delete: |p0| unsafe {
            CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

impl CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"function foo_closure() {  return function(a, b, c) {    return a + b + c;  }}const _foo_closure = foo_closure();%PrepareFunctionForOptimization(_foo_closure);function foo(x, y, z) {  return %ObserveNode(foo_closure().apply(null, [x, y, z]));}%PrepareFunctionForOptimization(foo_closure);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo_closure);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43)".as_ptr(), rt::zeroed!(allocator<i8>));
            CallsWithArrayLikeOrSpreadTest::compile_run_with_node_observer(
                this as *mut CallsWithArrayLikeOrSpreadTest,
                t.live(),
                126,
                IrOpcodeValue::JSCall,
                /* not JSCallWithArrayLike */ IrOpcodeValue::JSCall,
                IrOpcodeValue::Phi,
            );
        }
    }
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_CLOSURE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_calls_with_array_like_or_spread_test_reduce_js_create_closure_test_test_info() {
    *CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_CLOSURE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CallsWithArrayLikeOrSpreadTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReduceJSCreateClosure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            get_type_id_calls_with_array_like_or_spread_test(),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                91,
            ),
            UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest>>(TestFactoryImplVtable::<CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest>::new_calls_with_array_like_or_spread_test_reduce_js_create_closure_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::construct(this as *mut CallsWithArrayLikeOrSpreadTest);
        *(this as *mut *const rt::Table) =
            &raw const CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_CLOSURE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::destroy(this as *mut CallsWithArrayLikeOrSpreadTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTestVtable {
    pub destroy: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest),
    pub delete: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest),
    pub set_up: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest),
    pub tear_down: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest),
    pub test_body: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest),
    pub setup:
        unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_CLOSURE_TEST_VTABLE: rt::Const<(
    rt::VTable<CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTestVtable {
        destroy: CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest::destroy,
        delete: |p0| unsafe {
            CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

impl CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"function sum_js3(a, b, c) {  return this.x + a + b + c;}function foo(x, y ,z) {  return %ObserveNode(sum_js3.bind({x : 42}).apply(null, [ x, y, z ]));}%PrepareFunctionForOptimization(sum_js3);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43)".as_ptr(), rt::zeroed!(allocator<i8>));
            CallsWithArrayLikeOrSpreadTest::compile_run_with_node_observer(
                this as *mut CallsWithArrayLikeOrSpreadTest,
                t.live(),
                168,
                IrOpcodeValue::JSCall,
                /* not JSCallWithArrayLike */ IrOpcodeValue::JSCall,
                IrOpcodeValue::Phi,
            );
        }
    }
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_BOUND_FUNCTION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_calls_with_array_like_or_spread_test_reduce_js_create_bound_function_test_test_info() {
    *CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_BOUND_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CallsWithArrayLikeOrSpreadTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReduceJSCreateBoundFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            get_type_id_calls_with_array_like_or_spread_test(),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                114,
            ),
            UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest>>(TestFactoryImplVtable::<CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest>::new_calls_with_array_like_or_spread_test_reduce_js_create_bound_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::construct(this as *mut CallsWithArrayLikeOrSpreadTest);
        *(this as *mut *const rt::Table) =
            &raw const CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_BOUND_FUNCTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::destroy(this as *mut CallsWithArrayLikeOrSpreadTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTestVtable {
    pub destroy: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest),
    pub delete: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest),
    pub set_up: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest),
    pub tear_down: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest),
    pub test_body: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest),
    pub setup: unsafe fn(
        *mut CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_BOUND_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTestVtable {
        destroy: CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest::destroy,
        delete: |p0| unsafe {
            CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn sum_f(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    let this_x = Maybe::<i32>::from_just_mut(&mut Value::int32_value(
        Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&FunctionCallbackInfo::<Value>::this_(info)),
            context,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<2, 2>(
                isolate,
                rt::literal(b"x\0"),
                NewStringType::Normal,
            )),
        ))),
        context,
    ));
    ReturnValue::<Value>::set_local::<Number>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Number::make_i32(
            isolate,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
                context,
            ))
            .wrapping_add(Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                context,
            )))
            .wrapping_add(this_x),
        ),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

impl CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        rt::object!(
            turbo_optimize_apply = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).turbo_optimize_apply, true)
        );
        let sum = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(sum_f),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>)))), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), Local::<Value>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"sum".as_ptr())), Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const sum), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>)))))), c"context() ->Global() ->Set(context(), NewString(\"sum\"), sum->GetFunction(context()).ToLocalChecked()) .FromJust()");
        let fun = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let class_name = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::new_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"the_class_name".as_ptr(),
        );
        FunctionTemplate::set_class_name(Local::<FunctionTemplate>::arrow(&raw const fun), class_name);
        let templ1 = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            fun,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const templ1) as *mut Template,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            c"x".as_ptr(),
            Local::<Data>::from_local_number(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_number(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                42.0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const templ1) as *mut Template,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            c"foo".as_ptr(),
            Local::<Data>::from_local_function_template(sum),
            NONE,
        );
        let instance1 = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ1),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"p".as_ptr()
                )),
                Local::<Value>::from_local_object(instance1)
            )),
            c"context() ->Global() ->Set(context(), NewString(\"p\"), instance1) .FromJust()"
        );
        rt::object!(basic_string<i8>, js_code = <basic_string<i8>>::construct_with_s(c"function bar(a, b) { return sum.apply(p, [a, b]); }%PrepareFunctionForOptimization(bar);bar(20, 22);%OptimizeFunctionOnNextCall(bar);bar(20, 22);".as_ptr(), rt::zeroed!(allocator<i8>)));
        let result_value =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                <basic_string<i8>>::c_str(js_code),
            );
        check!(Value::is_number(Local::<Value>::arrow(&raw const result_value)), c"result_value->IsNumber()");
        let result = Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result_value),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        check_eq!(result, 84, c"result == 84");
    }
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_CAPI_CALL_WITH_ARRAY_LIKE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_calls_with_array_like_or_spread_test_reduce_capi_call_with_array_like_test_test_info() {
    *CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_CAPI_CALL_WITH_ARRAY_LIKE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CallsWithArrayLikeOrSpreadTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReduceCAPICallWithArrayLike".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    146,
                );
                t_2.live()
            },
            get_type_id_calls_with_array_like_or_spread_test(),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".as_ptr(),
                146,
            ),
            UniquePtrCallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest>>(TestFactoryImplVtable::<CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest>::new_calls_with_array_like_or_spread_test_reduce_capi_call_with_array_like_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::construct(this as *mut CallsWithArrayLikeOrSpreadTest);
        *(this as *mut *const rt::Table) =
            &raw const CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_CAPI_CALL_WITH_ARRAY_LIKE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallsWithArrayLikeOrSpreadTest::destroy(this as *mut CallsWithArrayLikeOrSpreadTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTestVtable {
    pub destroy: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest),
    pub delete: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest),
    pub set_up: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest),
    pub tear_down: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest),
    pub test_body: unsafe fn(*mut CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest),
    pub setup: unsafe fn(
        *mut CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_CAPI_CALL_WITH_ARRAY_LIKE_TEST_VTABLE: rt::Const<(
    rt::VTable<CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTestVtable {
        destroy: CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest::destroy,
        delete: |p0| unsafe {
            CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
