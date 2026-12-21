// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc

use std::ptr;
use crate::include::v8_data::Data;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_primitive::{NewStringType, Number, String};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function, function_4};
use crate::lib::memory::{
    UniquePtrCallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest,
    UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest,
    UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest,
    UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest,
    UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::{check, check_eq};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserverObservation, ObservableNodeState};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::node_observer_tester::{ModificationObserver, ObserveNodeScope};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_calls_with_array_like_or_spread_test;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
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
pub struct CallsWithArrayLikeOrSpreadTest {
    pub base: TestWithContext,
}

rt::derives!(CallsWithArrayLikeOrSpreadTest, base: TestWithContext);

impl CallsWithArrayLikeOrSpreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    #[inline]
    pub unsafe fn compile_run_with_node_observer(
        &self,
        js_code: Ptr<string>,
        expected_result: i32,
        initial_call_opcode: IrOpcodeValue,
        updated_call_opcode1: IrOpcodeValue,
        updated_call_opcode2: IrOpcodeValue,
    ) {
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        rt::object!(turbo_optimize_apply = FlagScope::<bool>::construct(V8_FLAGS.p().turbo_optimize_apply.p(), true));
        // Note: Make sure to not capture stack locations (e.g. `this`) here since
        // these lambdas are executed on another thread.
        rt::object!(
            apply_call_observer = ModificationObserver::construct(
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *const Node>>(rt::function!(
                        move |node: Ptr<Node>| {
                            check_eq!(initial_call_opcode, node.opcode(), c"initial_call_opcode == node->opcode()");
                        }
                    ))
                    .0
                ),
                Ptr::to(
                    &mut rt::scoped::<function_4<*const Node, *const ObservableNodeState, i32>>(rt::function!(
                        move |node: Ptr<Node>, old_state: Ptr<ObservableNodeState>| if updated_call_opcode1
                            == node.opcode()
                        {
                            NodeObserverObservation::Continue
                        } else {
                            check!(updated_call_opcode2 == node.opcode(), c"updated_call_opcode2 == node->opcode()");
                            NodeObserverObservation::Stop
                        }
                    ))
                    .0
                )
            )
        );
        let _scope = rt::scoped(ObserveNodeScope::new(TestWithIsolate::i_isolate(self), apply_call_observer.cast()));
        let result_value = TestWithIsolate::run_js(self, js_code.c_str());
        check!(result_value.is_number(), c"result_value->IsNumber()");
        let result = Ptr::to(&mut result_value.int32_value(self.context())).from_just_move();
        check_eq!(result, expected_result, c"result == expected_result");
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
        type_info: ptr::null(),
        slots: CallsWithArrayLikeOrSpreadTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

rt::derives!(CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest, base: CallsWithArrayLikeOrSpreadTest);

impl CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest {
    pub unsafe fn test_body(&self) {
        self.compile_run_with_node_observer(Ptr::to(&mut rt::scoped(string::with_value(c"function sum_js3(a, b, c) { return a + b + c; }function foo(x, y, z) {  return %ObserveNode(sum_js3.apply(null, [x, y, z]));}%PrepareFunctionForOptimization(sum_js3);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43);".p(), rt::zeroed!(allocator<i8>))).0), 126, IrOpcodeValue::JSCall, /* not JSCallWithArrayLike */ IrOpcodeValue::JSCall, IrOpcodeValue::Phi); // js_call => Phi when the call is inlined.
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CallsWithArrayLikeOrSpreadTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceJSCallWithArrayLike".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 58)).0), get_type_id_calls_with_array_like_or_spread_test(), SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), 58), SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), 58), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest>(TestFactoryImpl::<CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest>::new_calls_with_array_like_or_spread_test_reduce_js_call_with_array_like_test())).0).release().cast())
    };
}

impl CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CallsWithArrayLikeOrSpreadTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CALL_WITH_ARRAY_LIKE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallsWithArrayLikeOrSpreadTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTestReduceJSCallWithArrayLikeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

rt::derives!(CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest, base: CallsWithArrayLikeOrSpreadTest);

impl CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest {
    pub unsafe fn test_body(&self) {
        self.compile_run_with_node_observer(Ptr::to(&mut rt::scoped(string::with_value(c"function sum_js3(a, b, c) { return a + b + c; }function foo(x, y, z) {  const numbers = [x, y, z];  return %ObserveNode(sum_js3(...numbers));}%PrepareFunctionForOptimization(sum_js3);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43)".p(), rt::zeroed!(allocator<i8>))).0), 126, IrOpcodeValue::JSCallWithSpread, /* not JSCallWithSpread */ IrOpcodeValue::JSCall, IrOpcodeValue::Phi);
    }
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CALL_WITH_SPREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_calls_with_array_like_or_spread_test_reduce_js_call_with_spread_test_test_info() {
    *CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CALL_WITH_SPREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CallsWithArrayLikeOrSpreadTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceJSCallWithSpread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 74)).0), get_type_id_calls_with_array_like_or_spread_test(), SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), 74), SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), 74), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest>(TestFactoryImpl::<CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest>::new_calls_with_array_like_or_spread_test_reduce_js_call_with_spread_test())).0).release().cast())
    };
}

impl CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CallsWithArrayLikeOrSpreadTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CALL_WITH_SPREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallsWithArrayLikeOrSpreadTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTestReduceJSCallWithSpreadTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

rt::derives!(CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest, base: CallsWithArrayLikeOrSpreadTest);

impl CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest {
    pub unsafe fn test_body(&self) {
        self.compile_run_with_node_observer(Ptr::to(&mut rt::scoped(string::with_value(c"function foo_closure() {  return function(a, b, c) {    return a + b + c;  }}const _foo_closure = foo_closure();%PrepareFunctionForOptimization(_foo_closure);function foo(x, y, z) {  return %ObserveNode(foo_closure().apply(null, [x, y, z]));}%PrepareFunctionForOptimization(foo_closure);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo_closure);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43)".p(), rt::zeroed!(allocator<i8>))).0), 126, IrOpcodeValue::JSCall, /* not JSCallWithArrayLike */ IrOpcodeValue::JSCall, IrOpcodeValue::Phi);
    }
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_CLOSURE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_calls_with_array_like_or_spread_test_reduce_js_create_closure_test_test_info() {
    *CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_CLOSURE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CallsWithArrayLikeOrSpreadTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceJSCreateClosure".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 91)).0), get_type_id_calls_with_array_like_or_spread_test(), SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), 91), SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), 91), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest>(TestFactoryImpl::<CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest>::new_calls_with_array_like_or_spread_test_reduce_js_create_closure_test())).0).release().cast())
    };
}

impl CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CallsWithArrayLikeOrSpreadTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_CLOSURE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallsWithArrayLikeOrSpreadTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTestReduceJSCreateClosureTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

rt::derives!(CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest, base: CallsWithArrayLikeOrSpreadTest);

impl CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest {
    pub unsafe fn test_body(&self) {
        self.compile_run_with_node_observer(Ptr::to(&mut rt::scoped(string::with_value(c"function sum_js3(a, b, c) {  return this.x + a + b + c;}function foo(x, y ,z) {  return %ObserveNode(sum_js3.bind({x : 42}).apply(null, [ x, y, z ]));}%PrepareFunctionForOptimization(sum_js3);%PrepareFunctionForOptimization(foo);foo(41, 42, 43);%OptimizeFunctionOnNextCall(foo);foo(41, 42, 43)".p(), rt::zeroed!(allocator<i8>))).0), 168, IrOpcodeValue::JSCall, /* not JSCallWithArrayLike */ IrOpcodeValue::JSCall, IrOpcodeValue::Phi);
    }
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_BOUND_FUNCTION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_calls_with_array_like_or_spread_test_reduce_js_create_bound_function_test_test_info() {
    *CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_BOUND_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CallsWithArrayLikeOrSpreadTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceJSCreateBoundFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 114)).0), get_type_id_calls_with_array_like_or_spread_test(), SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), 114), SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), 114), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest>(TestFactoryImpl::<CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest>::new_calls_with_array_like_or_spread_test_reduce_js_create_bound_function_test())).0).release().cast())
    };
}

impl CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CallsWithArrayLikeOrSpreadTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_JS_CREATE_BOUND_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallsWithArrayLikeOrSpreadTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTestReduceJSCreateBoundFunctionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn sum_f(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = info.get_isolate();
    let context = isolate.get_current_context();
    let this_x = Ptr::to(
        &mut Ptr::to(&mut info.this_().get(
            context,
            Local::from_local(String::new_from_utf8_literal_with_type::<2, 2>(
                isolate,
                Ptr::new(rt::literal(b"x\0")),
                NewStringType::Normal,
            )),
        ))
        .to_local_checked()
        .int32_value(context),
    )
    .from_just_move();
    Ptr::to(&mut info.get_return_value()).set_local(Number::make_i32(
        isolate,
        Ptr::to(&mut info.index(0).int32_value(context))
            .from_just_move()
            .wrapping_add(Ptr::to(&mut info.index(1).int32_value(context)).from_just_move())
            .wrapping_add(this_x),
    ));
}

pub unsafe fn sum_f_plain(p0: *const FunctionCallbackInfo<Value>) { sum_f(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest {
    pub base: CallsWithArrayLikeOrSpreadTest,
}

rt::derives!(CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest, base: CallsWithArrayLikeOrSpreadTest);

impl CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        rt::object!(turbo_optimize_apply = FlagScope::<bool>::construct(V8_FLAGS.p().turbo_optimize_apply.p(), true));
        let sum = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
            Some(sum_f_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        check!(Ptr::to(&mut self.context().global().set(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"sum".p())), Local::from_local_function(Ptr::to(&mut sum.get_function(self.context())).to_local_checked()))).from_just_move(), c"context() ->Global() ->Set(context(), NewString(\"sum\"), sum->GetFunction(context()).ToLocalChecked()) .FromJust()");
        let fun = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let class_name = TestWithIsolate::new_string(self, c"the_class_name".p());
        fun.set_class_name(class_name);
        let templ1 = ObjectTemplate::make(TestWithIsolate::isolate(self), fun);
        templ1.set_isolate(
            TestWithIsolate::isolate(self),
            c"x".p(),
            Local::from_local_number(TestWithIsolate::new_number(self, 42.0)),
            NONE,
        );
        templ1.set_isolate(
            TestWithIsolate::isolate(self),
            c"foo".p(),
            Local::<Data>::from_local_function_template(sum),
            NONE,
        );
        let instance1 = Ptr::to(&mut templ1.new_instance(self.context())).to_local_checked();
        check!(
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"p".p())),
                Local::from_local_object(instance1)
            ))
            .from_just_move(),
            c"context() ->Global() ->Set(context(), NewString(\"p\"), instance1) .FromJust()"
        );
        rt::scoped!(string, js_code = string::with_value(c"function bar(a, b) { return sum.apply(p, [a, b]); }%PrepareFunctionForOptimization(bar);bar(20, 22);%OptimizeFunctionOnNextCall(bar);bar(20, 22);".p(), rt::zeroed!(allocator<i8>)));
        let result_value = TestWithIsolate::run_js(self, js_code.c_str());
        check!(result_value.is_number(), c"result_value->IsNumber()");
        let result = Ptr::to(&mut result_value.int32_value(self.context())).from_just_move();
        check_eq!(result, 84, c"result == 84");
    }
}

pub static CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_CAPI_CALL_WITH_ARRAY_LIKE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_calls_with_array_like_or_spread_test_reduce_capi_call_with_array_like_test_test_info() {
    *CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_CAPI_CALL_WITH_ARRAY_LIKE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CallsWithArrayLikeOrSpreadTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceCAPICallWithArrayLike".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 146)).0), get_type_id_calls_with_array_like_or_spread_test(), SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), 146), SuiteApiResolver::<CallsWithArrayLikeOrSpreadTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/calls-with-arraylike-or-spread-unittest.cc".p(), 146), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest>(TestFactoryImpl::<CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest>::new_calls_with_array_like_or_spread_test_reduce_capi_call_with_array_like_test())).0).release().cast())
    };
}

impl CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CallsWithArrayLikeOrSpreadTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CALLS_WITH_ARRAY_LIKE_OR_SPREAD_TEST_REDUCE_CAPI_CALL_WITH_ARRAY_LIKE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallsWithArrayLikeOrSpreadTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CallsWithArrayLikeOrSpreadTestReduceCAPICallWithArrayLikeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
