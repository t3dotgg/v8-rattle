// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/linkage-unittest.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::{CompilationDetails, NoCacheReason, Script, ScriptCompiler};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrLinkageTestTestFPLinkageStubCallTest, UniquePtrLinkageTestTestLinkageCreateTest,
    UniquePtrLinkageTestTestLinkageJSCallTest, UniquePtrLinkageTestTestLinkageJSFunctionIncomingTest,
    UniquePtrLinkageTestTestLinkageRuntimeCallTest, UniquePtrLinkageTestTestLinkageStubCallTest, allocator,
    make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::codegen::x64::register_x64::RETURN_REGISTER0;
use crate::src::common::globals::{AllocationType, NativesFlag, StubCallMode};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::objects::casting::cast;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::Context;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context_and_zone;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr_mutrtcvoid_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub unsafe fn compile_run(isolate: *mut Isolate, source: *const i8) -> Local<Value> {
    let context = Isolate::get_current_context(isolate);
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), context))
}

pub static DUMMY_OPERATOR: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_dummy_operator() {
    Operator::construct(
        DUMMY_OPERATOR.p(),
        IrOpcodeValue::Parameter as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"dummy".as_ptr(),
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

/// So we can get a real JS function.
pub unsafe fn compile(
    isolate: *mut isolate::Isolate,
    source: basic_string_view<i8, CharTraitsI8>,
) -> Handle<JSFunction> {
    let source_code = Factory::new_string_from_utf8(isolate::Isolate::factory(isolate), source, AllocationType::Young)
        .to_handle_checked();
    let mut compilation_details = CompilationDetails::new();
    let shared = Compiler::get_shared_function_info_for_script(
        isolate,
        source_code,
        &ScriptDetails::new(),
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
        NativesFlag::NOT_NATIVES_CODE,
        &raw mut compilation_details,
    )
    .to_handle_checked();
    {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                shared,
                DirectHandle::<Context>::from_handle_native_context(isolate::Isolate::native_context(isolate))
            )
        );
        JSFunctionBuilder::build(t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestLinkageCreateTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl LinkageTestTestLinkageCreateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = compile(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"a + b".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        );
        let shared = Handle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow()),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
        );
        rt::object!(
            info = OptimizedCompilationInfo::construct_with_zone(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                shared,
                function,
                CodeKind::TURBOFAN_JS
            )
        );
        let call_descriptor = Linkage::compute_incoming(OptimizedCompilationInfo::zone(info), info);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid_2::<CallDescriptor>(
                &raw mut gtest_ar,
                c"call_descriptor".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const call_descriptor,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLinkageTestTestLinkageCreateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LinkageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestLinkageCreate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                67,
            ),
            UniquePtrLinkageTestTestLinkageCreateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LinkageTestTestLinkageCreateTest>>(TestFactoryImplVtable::<LinkageTestTestLinkageCreateTest>::new_linkage_test_test_linkage_create_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTestTestLinkageCreateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LINKAGE_TEST_TEST_LINKAGE_CREATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestLinkageCreateTestVtable {
    pub destroy: unsafe fn(*mut LinkageTestTestLinkageCreateTest),
    pub delete: unsafe fn(*mut LinkageTestTestLinkageCreateTest),
    pub set_up: unsafe fn(*mut LinkageTestTestLinkageCreateTest),
    pub tear_down: unsafe fn(*mut LinkageTestTestLinkageCreateTest),
    pub test_body: unsafe fn(*mut LinkageTestTestLinkageCreateTest),
    pub setup: unsafe fn(*mut LinkageTestTestLinkageCreateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TEST_TEST_LINKAGE_CREATE_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTestTestLinkageCreateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTestTestLinkageCreateTestVtable {
        destroy: LinkageTestTestLinkageCreateTest::destroy,
        delete: |p0| unsafe {
            LinkageTestTestLinkageCreateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTestTestLinkageCreateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestLinkageJSFunctionIncomingTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl LinkageTestTestLinkageJSFunctionIncomingTest {
    pub unsafe fn test_body(this: *mut Self) {
        for index in 0..4usize {
            let source = *array::<*const i8, 4>::index_const(TEST_BODY_SOURCES.p(), index);
            let function = cast::<Handle<JSReceiver>, Handle<JSFunction>, JSFunction, JSReceiver>(
                Utils::open_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    ),
                    source,
                )))),
            );
            let shared = Handle::<SharedFunctionInfo>::with_object(
                JSFunction::shared(function.arrow().arrow()),
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
            );
            rt::object!(
                info = OptimizedCompilationInfo::construct_with_zone(
                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                    ),
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext
                    ),
                    shared,
                    function,
                    CodeKind::TURBOFAN_JS
                )
            );
            let call_descriptor = Linkage::compute_incoming(OptimizedCompilationInfo::zone(info), info);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_ptr_mutrtcvoid_2::<CallDescriptor>(
                    &raw mut gtest_ar,
                    c"call_descriptor".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const call_descriptor,
                    &std::ptr::null_mut::<rt::c_void>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            87,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"static_cast<int>(1 + index)".as_ptr(),
                    c"static_cast<int>(call_descriptor->JSParameterCount())".as_ptr(),
                    &((1 + index) as i32),
                    &(CallDescriptor::js_parameter_count(call_descriptor) as i32),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            90,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"1".as_ptr(),
                    c"static_cast<int>(call_descriptor->ReturnCount())".as_ptr(),
                    &1,
                    &(CallDescriptor::return_count(call_descriptor) as i32),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            91,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<OperatorProperty, Flags<OperatorProperty, u8>>(
                    &raw mut gtest_ar,
                    c"Operator::kNoProperties".as_ptr(),
                    c"call_descriptor->properties()".as_ptr(),
                    &OperatorProperty::NoProperties,
                    &CallDescriptor::properties(call_descriptor),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            92,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CallDescriptor::is_js_function_call(
                            call_descriptor
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                                __size: 49,
                                _of: std::marker::PhantomData,
                            },
                            93,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"call_descriptor->IsJSFunctionCall()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static LINKAGE_TEST_TEST_LINKAGE_JS_FUNCTION_INCOMING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_linkage_test_test_linkage_js_function_incoming_test_test_info() {
    *LINKAGE_TEST_TEST_LINKAGE_JS_FUNCTION_INCOMING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLinkageTestTestLinkageJSFunctionIncomingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LinkageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestLinkageJSFunctionIncoming".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                76,
            ),
            UniquePtrLinkageTestTestLinkageJSFunctionIncomingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LinkageTestTestLinkageJSFunctionIncomingTest>>(TestFactoryImplVtable::<LinkageTestTestLinkageJSFunctionIncomingTest>::new_linkage_test_test_linkage_js_function_incoming_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_SOURCES: rt::Const<array<*const i8, 4>> = rt::Const::new(array::<*const i8, 4> {
    __elems: [
        c"(function() { })".as_ptr(),
        c"(function(a) { })".as_ptr(),
        c"(function(a,b) { })".as_ptr(),
        c"(function(a,b,c) { })".as_ptr(),
    ],
});

impl LinkageTestTestLinkageJSFunctionIncomingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LINKAGE_TEST_TEST_LINKAGE_JS_FUNCTION_INCOMING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestLinkageJSFunctionIncomingTestVtable {
    pub destroy: unsafe fn(*mut LinkageTestTestLinkageJSFunctionIncomingTest),
    pub delete: unsafe fn(*mut LinkageTestTestLinkageJSFunctionIncomingTest),
    pub set_up: unsafe fn(*mut LinkageTestTestLinkageJSFunctionIncomingTest),
    pub tear_down: unsafe fn(*mut LinkageTestTestLinkageJSFunctionIncomingTest),
    pub test_body: unsafe fn(*mut LinkageTestTestLinkageJSFunctionIncomingTest),
    pub setup: unsafe fn(*mut LinkageTestTestLinkageJSFunctionIncomingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TEST_TEST_LINKAGE_JS_FUNCTION_INCOMING_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTestTestLinkageJSFunctionIncomingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTestTestLinkageJSFunctionIncomingTestVtable {
        destroy: LinkageTestTestLinkageJSFunctionIncomingTest::destroy,
        delete: |p0| unsafe {
            LinkageTestTestLinkageJSFunctionIncomingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTestTestLinkageJSFunctionIncomingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestLinkageJSCallTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl LinkageTestTestLinkageJSCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = compile(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"a + c".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        );
        let shared = Handle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow()),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
        );
        rt::object!(
            info = OptimizedCompilationInfo::construct_with_zone(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                shared,
                function,
                CodeKind::TURBOFAN_JS
            )
        );
        // Test parameter counts from 0 to 10
        for param_count in rt::values(
            array::<i32, 11>::begin_const(PARAM_COUNTS.p()).__i,
            array::<i32, 11>::end_const(PARAM_COUNTS.p()).__i,
        ) {
            let call_descriptor = Linkage::get_js_call_descriptor(
                OptimizedCompilationInfo::zone(info),
                false,
                param_count,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_ptr_mutrtcvoid_2::<CallDescriptor>(
                    &raw mut gtest_ar,
                    c"call_descriptor".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const call_descriptor,
                    &std::ptr::null_mut::<rt::c_void>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            109,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"param_count".as_ptr(),
                    c"static_cast<int>(call_descriptor->JSParameterCount())".as_ptr(),
                    &raw const param_count,
                    &(CallDescriptor::js_parameter_count(call_descriptor) as i32),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            111,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"1".as_ptr(),
                    c"static_cast<int>(call_descriptor->ReturnCount())".as_ptr(),
                    &1,
                    &(CallDescriptor::return_count(call_descriptor) as i32),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            112,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<OperatorProperty, Flags<OperatorProperty, u8>>(
                    &raw mut gtest_ar,
                    c"Operator::kNoProperties".as_ptr(),
                    c"call_descriptor->properties()".as_ptr(),
                    &OperatorProperty::NoProperties,
                    &CallDescriptor::properties(call_descriptor),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            113,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CallDescriptor::is_js_function_call(
                            call_descriptor
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                                __size: 49,
                                _of: std::marker::PhantomData,
                            },
                            114,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"call_descriptor->IsJSFunctionCall()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static LINKAGE_TEST_TEST_LINKAGE_JS_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_linkage_test_test_linkage_js_call_test_test_info() {
    *LINKAGE_TEST_TEST_LINKAGE_JS_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLinkageTestTestLinkageJSCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LinkageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestLinkageJSCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrLinkageTestTestLinkageJSCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LinkageTestTestLinkageJSCallTest>>(TestFactoryImplVtable::<LinkageTestTestLinkageJSCallTest>::new_linkage_test_test_linkage_js_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Test parameter counts from 0 to 10
pub static PARAM_COUNTS: rt::Const<array<i32, 11>> =
    rt::Const::new(array::<i32, 11> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10] });

impl LinkageTestTestLinkageJSCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LINKAGE_TEST_TEST_LINKAGE_JS_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestLinkageJSCallTestVtable {
    pub destroy: unsafe fn(*mut LinkageTestTestLinkageJSCallTest),
    pub delete: unsafe fn(*mut LinkageTestTestLinkageJSCallTest),
    pub set_up: unsafe fn(*mut LinkageTestTestLinkageJSCallTest),
    pub tear_down: unsafe fn(*mut LinkageTestTestLinkageJSCallTest),
    pub test_body: unsafe fn(*mut LinkageTestTestLinkageJSCallTest),
    pub setup: unsafe fn(*mut LinkageTestTestLinkageJSCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TEST_TEST_LINKAGE_JS_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTestTestLinkageJSCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTestTestLinkageJSCallTestVtable {
        destroy: LinkageTestTestLinkageJSCallTest::destroy,
        delete: |p0| unsafe {
            LinkageTestTestLinkageJSCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTestTestLinkageJSCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestLinkageRuntimeCallTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl LinkageTestTestLinkageRuntimeCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        // TODO(titzer): test linkage creation for outgoing runtime calls.
    }
}

pub static LINKAGE_TEST_TEST_LINKAGE_RUNTIME_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_linkage_test_test_linkage_runtime_call_test_test_info() {
    *LINKAGE_TEST_TEST_LINKAGE_RUNTIME_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLinkageTestTestLinkageRuntimeCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LinkageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestLinkageRuntimeCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    118,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                118,
            ),
            UniquePtrLinkageTestTestLinkageRuntimeCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LinkageTestTestLinkageRuntimeCallTest>>(TestFactoryImplVtable::<LinkageTestTestLinkageRuntimeCallTest>::new_linkage_test_test_linkage_runtime_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTestTestLinkageRuntimeCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LINKAGE_TEST_TEST_LINKAGE_RUNTIME_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestLinkageRuntimeCallTestVtable {
    pub destroy: unsafe fn(*mut LinkageTestTestLinkageRuntimeCallTest),
    pub delete: unsafe fn(*mut LinkageTestTestLinkageRuntimeCallTest),
    pub set_up: unsafe fn(*mut LinkageTestTestLinkageRuntimeCallTest),
    pub tear_down: unsafe fn(*mut LinkageTestTestLinkageRuntimeCallTest),
    pub test_body: unsafe fn(*mut LinkageTestTestLinkageRuntimeCallTest),
    pub setup: unsafe fn(*mut LinkageTestTestLinkageRuntimeCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TEST_TEST_LINKAGE_RUNTIME_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTestTestLinkageRuntimeCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTestTestLinkageRuntimeCallTestVtable {
        destroy: LinkageTestTestLinkageRuntimeCallTest::destroy,
        delete: |p0| unsafe {
            LinkageTestTestLinkageRuntimeCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTestTestLinkageRuntimeCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestLinkageStubCallTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl LinkageTestTestLinkageStubCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        // TODO(bbudge) Add tests for FP registers.
        let isolate_ptr =
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext);
        rt::object!(zone = Zone::construct(isolate::Isolate::allocator(isolate_ptr), c"TestBody".as_ptr()));
        let callable = Builtins::CallableFor(isolate_ptr, builtin::ToNumber);
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"test".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData
                },
                zone,
                CodeKind::FOR_TESTING,
                builtin::NoBuiltinId
            )
        );
        let call_descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &callable.descriptor(),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid_2::<CallDescriptor>(
                &raw mut gtest_ar,
                c"call_descriptor".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const call_descriptor,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"static_cast<int>(call_descriptor->ParameterSlotCount())".as_ptr(),
                &0,
                &(CallDescriptor::parameter_slot_count(call_descriptor) as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"static_cast<int>(call_descriptor->ReturnCount())".as_ptr(),
                &1,
                &(CallDescriptor::return_count(call_descriptor) as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<OperatorProperty, Flags<OperatorProperty, u8>>(
                &raw mut gtest_ar,
                c"Operator::kNoProperties".as_ptr(),
                c"call_descriptor->properties()".as_ptr(),
                &OperatorProperty::NoProperties,
                &CallDescriptor::properties(call_descriptor),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::is_js_function_call(call_descriptor)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_descriptor->IsJSFunctionCall()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MachineType, MachineType>(
                &raw mut gtest_ar,
                c"call_descriptor->GetParameterType(0)".as_ptr(),
                c"MachineType::AnyTagged()".as_ptr(),
                &CallDescriptor::get_parameter_type(call_descriptor, 0),
                &MachineType::AnyTagged(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MachineType, MachineType>(
                &raw mut gtest_ar,
                c"call_descriptor->GetReturnType(0)".as_ptr(),
                c"MachineType::AnyTagged()".as_ptr(),
                &CallDescriptor::get_return_type(call_descriptor, 0),
                &MachineType::AnyTagged(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // TODO(titzer): test linkage creation for outgoing stub calls.
    }
}

pub static LINKAGE_TEST_TEST_LINKAGE_STUB_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_linkage_test_test_linkage_stub_call_test_test_info() {
    *LINKAGE_TEST_TEST_LINKAGE_STUB_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLinkageTestTestLinkageStubCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LinkageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestLinkageStubCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                122,
            ),
            UniquePtrLinkageTestTestLinkageStubCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LinkageTestTestLinkageStubCallTest>>(TestFactoryImplVtable::<LinkageTestTestLinkageStubCallTest>::new_linkage_test_test_linkage_stub_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTestTestLinkageStubCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LINKAGE_TEST_TEST_LINKAGE_STUB_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestLinkageStubCallTestVtable {
    pub destroy: unsafe fn(*mut LinkageTestTestLinkageStubCallTest),
    pub delete: unsafe fn(*mut LinkageTestTestLinkageStubCallTest),
    pub set_up: unsafe fn(*mut LinkageTestTestLinkageStubCallTest),
    pub tear_down: unsafe fn(*mut LinkageTestTestLinkageStubCallTest),
    pub test_body: unsafe fn(*mut LinkageTestTestLinkageStubCallTest),
    pub setup: unsafe fn(*mut LinkageTestTestLinkageStubCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TEST_TEST_LINKAGE_STUB_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTestTestLinkageStubCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTestTestLinkageStubCallTestVtable {
        destroy: LinkageTestTestLinkageStubCallTest::destroy,
        delete: |p0| unsafe {
            LinkageTestTestLinkageStubCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTestTestLinkageStubCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestFPLinkageStubCallTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl LinkageTestTestFPLinkageStubCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate_ptr =
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext);
        rt::object!(zone = Zone::construct(isolate::Isolate::allocator(isolate_ptr), c"TestBody".as_ptr()));
        let callable = Builtins::CallableFor(isolate_ptr, builtin::WasmFloat64ToNumber);
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"test".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData
                },
                zone,
                CodeKind::FOR_TESTING,
                builtin::NoBuiltinId
            )
        );
        let call_descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &callable.descriptor(),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid_2::<CallDescriptor>(
                &raw mut gtest_ar,
                c"call_descriptor".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const call_descriptor,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"static_cast<int>(call_descriptor->ParameterSlotCount())".as_ptr(),
                &0,
                &(CallDescriptor::parameter_slot_count(call_descriptor) as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"static_cast<int>(call_descriptor->ParameterCount())".as_ptr(),
                &1,
                &(CallDescriptor::parameter_count(call_descriptor) as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"static_cast<int>(call_descriptor->ReturnCount())".as_ptr(),
                &1,
                &(CallDescriptor::return_count(call_descriptor) as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<OperatorProperty, Flags<OperatorProperty, u8>>(
                &raw mut gtest_ar,
                c"Operator::kNoProperties".as_ptr(),
                c"call_descriptor->properties()".as_ptr(),
                &OperatorProperty::NoProperties,
                &CallDescriptor::properties(call_descriptor),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::is_js_function_call(call_descriptor)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_descriptor->IsJSFunctionCall()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MachineType, MachineType>(
                &raw mut gtest_ar,
                c"call_descriptor->GetInputType(1)".as_ptr(),
                c"MachineType::Float64()".as_ptr(),
                &CallDescriptor::get_input_type(call_descriptor, 1),
                &MachineType::Float64(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        CallDescriptor::get_input_location(call_descriptor, 1).is_register()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_descriptor->GetInputLocation(1).IsRegister()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MachineType, MachineType>(
                &raw mut gtest_ar,
                c"call_descriptor->GetReturnType(0)".as_ptr(),
                c"MachineType::AnyTagged()".as_ptr(),
                &CallDescriptor::get_return_type(call_descriptor, 0),
                &MachineType::AnyTagged(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        CallDescriptor::get_return_location(call_descriptor, 0).is_register()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_descriptor->GetReturnLocation(0).IsRegister()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i32(
                &raw mut gtest_ar,
                c"call_descriptor->GetReturnLocation(0).GetLocation()".as_ptr(),
                c"kReturnRegister0.code()".as_ptr(),
                &CallDescriptor::get_return_location(call_descriptor, 0).get_location(),
                &RETURN_REGISTER0.base.code(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LINKAGE_TEST_TEST_FP_LINKAGE_STUB_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_linkage_test_test_fp_linkage_stub_call_test_test_info() {
    *LINKAGE_TEST_TEST_FP_LINKAGE_STUB_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLinkageTestTestFPLinkageStubCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LinkageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestFPLinkageStubCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    143,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                143,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                143,
            ),
            UniquePtrLinkageTestTestFPLinkageStubCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LinkageTestTestFPLinkageStubCallTest>>(TestFactoryImplVtable::<LinkageTestTestFPLinkageStubCallTest>::new_linkage_test_test_fp_linkage_stub_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTestTestFPLinkageStubCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LINKAGE_TEST_TEST_FP_LINKAGE_STUB_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestFPLinkageStubCallTestVtable {
    pub destroy: unsafe fn(*mut LinkageTestTestFPLinkageStubCallTest),
    pub delete: unsafe fn(*mut LinkageTestTestFPLinkageStubCallTest),
    pub set_up: unsafe fn(*mut LinkageTestTestFPLinkageStubCallTest),
    pub tear_down: unsafe fn(*mut LinkageTestTestFPLinkageStubCallTest),
    pub test_body: unsafe fn(*mut LinkageTestTestFPLinkageStubCallTest),
    pub setup: unsafe fn(*mut LinkageTestTestFPLinkageStubCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TEST_TEST_FP_LINKAGE_STUB_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTestTestFPLinkageStubCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTestTestFPLinkageStubCallTestVtable {
        destroy: LinkageTestTestFPLinkageStubCallTest::destroy,
        delete: |p0| unsafe {
            LinkageTestTestFPLinkageStubCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTestTestFPLinkageStubCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
