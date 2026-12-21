// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/linkage-unittest.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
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
use crate::lib::string::string;
use crate::lib::string_view::string_view;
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
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::objects::casting::cast;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::Context;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context_and_zone;
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithNativeContext, TestWithNativeContextAndZone, TestWithPlatform, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_ne_2, assert_ne_3, expect_eq,
    expect_false, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn compile_run(isolate: Ptr<Isolate>, source: Ptr<i8>) -> Local<Value> {
    let context = isolate.get_current_context();
    let script = Ptr::to(&mut Script::compile(
        context,
        Ptr::to(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)).to_local_checked(),
        Ptr::null(),
    ))
    .to_local_checked();
    Ptr::to(&mut script.run(context)).to_local_checked()
}

pub static DUMMY_OPERATOR: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_dummy_operator() {
    DUMMY_OPERATOR.p().construct(
        IrOpcodeValue::Parameter as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"dummy".p(),
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

/// So we can get a real JS function.
pub unsafe fn compile(isolate: Ptr<isolate::Isolate>, source: string_view) -> Handle_2<JSFunction> {
    let source_code = isolate.factory().new_string_from_utf8(source, AllocationType::Young).to_handle_checked();
    let mut compilation_details = CompilationDetails::new();
    let shared = Compiler::get_shared_function_info_for_script(
        isolate,
        source_code,
        Ptr::to(&mut ScriptDetails::new()),
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
        NativesFlag::NOT_NATIVES_CODE,
        compilation_details.p(),
    )
    .to_handle_checked();
    rt::local!(
        t = JSFunctionBuilder::construct(
            isolate,
            shared,
            <DirectHandle<Context>>::from_handle_native_context(isolate.native_context())
        )
    );
    t.build()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTestTestLinkageCreateTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(LinkageTestTestLinkageCreateTest, base: TestWithNativeContextAndZone);

impl LinkageTestTestLinkageCreateTest {
    pub unsafe fn test_body(&self) {
        let function = compile(TestWithNativeContext::isolate(self), string_view::of(c"a + b"));
        let shared = Handle_2::with_object(function.shared(), TestWithNativeContext::isolate(self));
        rt::object!(
            info = OptimizedCompilationInfo::construct_with_zone(
                self.zone(),
                TestWithNativeContext::isolate(self),
                shared,
                function,
                CodeKind::TURBOFAN_JS
            )
        );
        let call_descriptor = Linkage::compute_incoming(info.zone(), info);
        assert_ne_3!(
            call_descriptor.p(),
            Ptr::to(&mut Ptr::null()),
            CallDescriptor,
            c"call_descriptor",
            c"../../test/unittests/compiler/linkage-unittest.cc",
            73
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TestLinkageCreate".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/linkage-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    67,
                ))
                .0,
            ),
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".p(),
                67,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".p(),
                67,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLinkageTestTestLinkageCreateTest>(
                    TestFactoryImpl::<LinkageTestTestLinkageCreateTest>::new_linkage_test_test_linkage_create_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LinkageTestTestLinkageCreateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LINKAGE_TEST_TEST_LINKAGE_CREATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTestTestLinkageCreateTestVtable {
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
pub struct LinkageTestTestLinkageJSFunctionIncomingTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(LinkageTestTestLinkageJSFunctionIncomingTest, base: TestWithNativeContextAndZone);

impl LinkageTestTestLinkageJSFunctionIncomingTest {
    pub unsafe fn test_body(&self) {
        for index in 0..4usize {
            let source = *TEST_BODY_SOURCES.p().index(index);
            let function = cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(Utils::open_handle_function(
                Local::<Function>::cast(compile_run(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                    source,
                ))
                .deref(),
            ));
            let shared = Handle_2::with_object(function.shared(), TestWithNativeContext::isolate(self));
            rt::object!(
                info = OptimizedCompilationInfo::construct_with_zone(
                    self.zone(),
                    TestWithNativeContext::isolate(self),
                    shared,
                    function,
                    CodeKind::TURBOFAN_JS
                )
            );
            let call_descriptor = Linkage::compute_incoming(info.zone(), info);
            assert_ne_2!(
                call_descriptor.p(),
                Ptr::to(&mut Ptr::null()),
                CallDescriptor,
                c"call_descriptor",
                c"../../test/unittests/compiler/linkage-unittest.cc",
                87
            );
            expect_eq!(
                Ptr::to(&mut ((1 + index) as i32)),
                Ptr::to(&mut (call_descriptor.js_parameter_count() as i32)),
                i32,
                i32,
                c"static_cast<int>(1 + index)",
                c"static_cast<int>(call_descriptor->JSParameterCount())",
                c"../../test/unittests/compiler/linkage-unittest.cc",
                90
            );
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut (call_descriptor.return_count() as i32)),
                i32,
                i32,
                c"1",
                c"static_cast<int>(call_descriptor->ReturnCount())",
                c"../../test/unittests/compiler/linkage-unittest.cc",
                91
            );
            expect_eq!(Ptr::to(&mut OperatorProperty::NoProperties), Ptr::to(&mut call_descriptor.properties()), OperatorProperty, Flags<OperatorProperty, u8>, c"Operator::kNoProperties", c"call_descriptor->properties()", c"../../test/unittests/compiler/linkage-unittest.cc", 92);
            expect_true_2!(
                call_descriptor.is_js_function_call(),
                c"../../test/unittests/compiler/linkage-unittest.cc",
                c"call_descriptor->IsJSFunctionCall()",
                93
            );
        }
    }
}

pub static LINKAGE_TEST_TEST_LINKAGE_JS_FUNCTION_INCOMING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_linkage_test_test_linkage_js_function_incoming_test_test_info() {
    *LINKAGE_TEST_TEST_LINKAGE_JS_FUNCTION_INCOMING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestLinkageJSFunctionIncoming".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 76)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-unittest.cc".p(), 76), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-unittest.cc".p(), 76), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTestTestLinkageJSFunctionIncomingTest>(TestFactoryImpl::<LinkageTestTestLinkageJSFunctionIncomingTest>::new_linkage_test_test_linkage_js_function_incoming_test())).0).release().cast())
    };
}

pub static TEST_BODY_SOURCES: rt::Const<array<Ptr<i8>, 4>> = rt::Const::new(array::<Ptr<i8>, 4> {
    __elems: [
        Ptr::new(c"(function() { })".as_ptr()),
        Ptr::new(c"(function(a) { })".as_ptr()),
        Ptr::new(c"(function(a,b) { })".as_ptr()),
        Ptr::new(c"(function(a,b,c) { })".as_ptr()),
    ],
});

impl LinkageTestTestLinkageJSFunctionIncomingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LINKAGE_TEST_TEST_LINKAGE_JS_FUNCTION_INCOMING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTestTestLinkageJSFunctionIncomingTestVtable {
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
pub struct LinkageTestTestLinkageJSCallTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(LinkageTestTestLinkageJSCallTest, base: TestWithNativeContextAndZone);

impl LinkageTestTestLinkageJSCallTest {
    pub unsafe fn test_body(&self) {
        let function = compile(TestWithNativeContext::isolate(self), string_view::of(c"a + c"));
        let shared = Handle_2::with_object(function.shared(), TestWithNativeContext::isolate(self));
        rt::object!(
            info = OptimizedCompilationInfo::construct_with_zone(
                self.zone(),
                TestWithNativeContext::isolate(self),
                shared,
                function,
                CodeKind::TURBOFAN_JS
            )
        );
        // Test parameter counts from 0 to 10
        for param_count in rt::values(PARAM_COUNTS.p().begin().__i, PARAM_COUNTS.p().end().__i) {
            let call_descriptor = Linkage::get_js_call_descriptor(
                info.zone(),
                false,
                param_count,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            );
            assert_ne_2!(
                call_descriptor.p(),
                Ptr::to(&mut Ptr::null()),
                CallDescriptor,
                c"call_descriptor",
                c"../../test/unittests/compiler/linkage-unittest.cc",
                109
            );
            expect_eq!(
                param_count.p(),
                Ptr::to(&mut (call_descriptor.js_parameter_count() as i32)),
                i32,
                i32,
                c"param_count",
                c"static_cast<int>(call_descriptor->JSParameterCount())",
                c"../../test/unittests/compiler/linkage-unittest.cc",
                111
            );
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut (call_descriptor.return_count() as i32)),
                i32,
                i32,
                c"1",
                c"static_cast<int>(call_descriptor->ReturnCount())",
                c"../../test/unittests/compiler/linkage-unittest.cc",
                112
            );
            expect_eq!(Ptr::to(&mut OperatorProperty::NoProperties), Ptr::to(&mut call_descriptor.properties()), OperatorProperty, Flags<OperatorProperty, u8>, c"Operator::kNoProperties", c"call_descriptor->properties()", c"../../test/unittests/compiler/linkage-unittest.cc", 113);
            expect_true_2!(
                call_descriptor.is_js_function_call(),
                c"../../test/unittests/compiler/linkage-unittest.cc",
                c"call_descriptor->IsJSFunctionCall()",
                114
            );
        }
    }
}

pub static LINKAGE_TEST_TEST_LINKAGE_JS_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_linkage_test_test_linkage_js_call_test_test_info() {
    *LINKAGE_TEST_TEST_LINKAGE_JS_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TestLinkageJSCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/linkage-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    97,
                ))
                .0,
            ),
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".p(),
                97,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".p(),
                97,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLinkageTestTestLinkageJSCallTest>(
                    TestFactoryImpl::<LinkageTestTestLinkageJSCallTest>::new_linkage_test_test_linkage_js_call_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

/// Test parameter counts from 0 to 10
pub static PARAM_COUNTS: rt::Const<array<i32, 11>> =
    rt::Const::new(array::<i32, 11> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10] });

impl LinkageTestTestLinkageJSCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LINKAGE_TEST_TEST_LINKAGE_JS_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTestTestLinkageJSCallTestVtable {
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
pub struct LinkageTestTestLinkageRuntimeCallTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(LinkageTestTestLinkageRuntimeCallTest, base: TestWithNativeContextAndZone);

impl LinkageTestTestLinkageRuntimeCallTest {
    pub unsafe fn test_body(&self) {
        // TODO(titzer): test linkage creation for outgoing runtime calls.
    }
}

pub static LINKAGE_TEST_TEST_LINKAGE_RUNTIME_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_linkage_test_test_linkage_runtime_call_test_test_info() {
    *LINKAGE_TEST_TEST_LINKAGE_RUNTIME_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestLinkageRuntimeCall".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 118)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-unittest.cc".p(), 118), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-unittest.cc".p(), 118), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTestTestLinkageRuntimeCallTest>(TestFactoryImpl::<LinkageTestTestLinkageRuntimeCallTest>::new_linkage_test_test_linkage_runtime_call_test())).0).release().cast())
    };
}

impl LinkageTestTestLinkageRuntimeCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LINKAGE_TEST_TEST_LINKAGE_RUNTIME_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTestTestLinkageRuntimeCallTestVtable {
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
pub struct LinkageTestTestLinkageStubCallTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(LinkageTestTestLinkageStubCallTest, base: TestWithNativeContextAndZone);

impl LinkageTestTestLinkageStubCallTest {
    pub unsafe fn test_body(&self) {
        // TODO(bbudge) Add tests for FP registers.
        let isolate_ptr = TestWithNativeContext::isolate(self);
        rt::object!(zone = Zone::construct(isolate_ptr.allocator(), c"TestBody".p()));
        let callable = Builtins::CallableFor(isolate_ptr, builtin::ToNumber);
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                string_view::of(c"test"),
                zone,
                CodeKind::FOR_TESTING,
                builtin::NoBuiltinId
            )
        );
        let call_descriptor = Linkage::get_stub_call_descriptor(
            zone,
            Ptr::to(&mut callable.descriptor()),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        assert_ne_2!(
            call_descriptor.p(),
            Ptr::to(&mut Ptr::null()),
            CallDescriptor,
            c"call_descriptor",
            c"../../test/unittests/compiler/linkage-unittest.cc",
            131
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut (call_descriptor.parameter_slot_count() as i32)),
            i32,
            i32,
            c"0",
            c"static_cast<int>(call_descriptor->ParameterSlotCount())",
            c"../../test/unittests/compiler/linkage-unittest.cc",
            132
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut (call_descriptor.return_count() as i32)),
            i32,
            i32,
            c"1",
            c"static_cast<int>(call_descriptor->ReturnCount())",
            c"../../test/unittests/compiler/linkage-unittest.cc",
            133
        );
        expect_eq!(Ptr::to(&mut OperatorProperty::NoProperties), Ptr::to(&mut call_descriptor.properties()), OperatorProperty, Flags<OperatorProperty, u8>, c"Operator::kNoProperties", c"call_descriptor->properties()", c"../../test/unittests/compiler/linkage-unittest.cc", 134);
        expect_false!(
            call_descriptor.is_js_function_call(),
            c"../../test/unittests/compiler/linkage-unittest.cc",
            c"call_descriptor->IsJSFunctionCall()",
            135
        );
        expect_eq!(
            Ptr::to(&mut call_descriptor.get_parameter_type(0)),
            Ptr::to(&mut MachineType::AnyTagged()),
            MachineType,
            MachineType,
            c"call_descriptor->GetParameterType(0)",
            c"MachineType::AnyTagged()",
            c"../../test/unittests/compiler/linkage-unittest.cc",
            137
        );
        expect_eq!(
            Ptr::to(&mut call_descriptor.get_return_type(0)),
            Ptr::to(&mut MachineType::AnyTagged()),
            MachineType,
            MachineType,
            c"call_descriptor->GetReturnType(0)",
            c"MachineType::AnyTagged()",
            c"../../test/unittests/compiler/linkage-unittest.cc",
            138
        );
        // TODO(titzer): test linkage creation for outgoing stub calls.
    }
}

pub static LINKAGE_TEST_TEST_LINKAGE_STUB_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_linkage_test_test_linkage_stub_call_test_test_info() {
    *LINKAGE_TEST_TEST_LINKAGE_STUB_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TestLinkageStubCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/linkage-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    122,
                ))
                .0,
            ),
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".p(),
                122,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-unittest.cc".p(),
                122,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLinkageTestTestLinkageStubCallTest>(
                    TestFactoryImpl::<LinkageTestTestLinkageStubCallTest>::new_linkage_test_test_linkage_stub_call_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LinkageTestTestLinkageStubCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LINKAGE_TEST_TEST_LINKAGE_STUB_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTestTestLinkageStubCallTestVtable {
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
pub struct LinkageTestTestFPLinkageStubCallTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(LinkageTestTestFPLinkageStubCallTest, base: TestWithNativeContextAndZone);

impl LinkageTestTestFPLinkageStubCallTest {
    pub unsafe fn test_body(&self) {
        let isolate_ptr = TestWithNativeContext::isolate(self);
        rt::object!(zone = Zone::construct(isolate_ptr.allocator(), c"TestBody".p()));
        let callable = Builtins::CallableFor(isolate_ptr, builtin::WasmFloat64ToNumber);
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                string_view::of(c"test"),
                zone,
                CodeKind::FOR_TESTING,
                builtin::NoBuiltinId
            )
        );
        let call_descriptor = Linkage::get_stub_call_descriptor(
            zone,
            Ptr::to(&mut callable.descriptor()),
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        assert_ne_2!(
            call_descriptor.p(),
            Ptr::to(&mut Ptr::null()),
            CallDescriptor,
            c"call_descriptor",
            c"../../test/unittests/compiler/linkage-unittest.cc",
            152
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut (call_descriptor.parameter_slot_count() as i32)),
            i32,
            i32,
            c"0",
            c"static_cast<int>(call_descriptor->ParameterSlotCount())",
            c"../../test/unittests/compiler/linkage-unittest.cc",
            153
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut (call_descriptor.parameter_count() as i32)),
            i32,
            i32,
            c"1",
            c"static_cast<int>(call_descriptor->ParameterCount())",
            c"../../test/unittests/compiler/linkage-unittest.cc",
            154
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut (call_descriptor.return_count() as i32)),
            i32,
            i32,
            c"1",
            c"static_cast<int>(call_descriptor->ReturnCount())",
            c"../../test/unittests/compiler/linkage-unittest.cc",
            155
        );
        expect_eq!(Ptr::to(&mut OperatorProperty::NoProperties), Ptr::to(&mut call_descriptor.properties()), OperatorProperty, Flags<OperatorProperty, u8>, c"Operator::kNoProperties", c"call_descriptor->properties()", c"../../test/unittests/compiler/linkage-unittest.cc", 156);
        expect_false!(
            call_descriptor.is_js_function_call(),
            c"../../test/unittests/compiler/linkage-unittest.cc",
            c"call_descriptor->IsJSFunctionCall()",
            157
        );
        expect_eq!(
            Ptr::to(&mut call_descriptor.get_input_type(1)),
            Ptr::to(&mut MachineType::Float64()),
            MachineType,
            MachineType,
            c"call_descriptor->GetInputType(1)",
            c"MachineType::Float64()",
            c"../../test/unittests/compiler/linkage-unittest.cc",
            159
        );
        expect_true!(
            call_descriptor.get_input_location(1).is_register(),
            c"../../test/unittests/compiler/linkage-unittest.cc",
            c"call_descriptor->GetInputLocation(1).IsRegister()",
            160
        );
        expect_eq!(
            Ptr::to(&mut call_descriptor.get_return_type(0)),
            Ptr::to(&mut MachineType::AnyTagged()),
            MachineType,
            MachineType,
            c"call_descriptor->GetReturnType(0)",
            c"MachineType::AnyTagged()",
            c"../../test/unittests/compiler/linkage-unittest.cc",
            161
        );
        expect_true!(
            call_descriptor.get_return_location(0).is_register(),
            c"../../test/unittests/compiler/linkage-unittest.cc",
            c"call_descriptor->GetReturnLocation(0).IsRegister()",
            162
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i32(c"call_descriptor->GetReturnLocation(0).GetLocation()".p(), c"kReturnRegister0.code()".p(), Ptr::to(&mut call_descriptor.get_return_location(0).get_location()), Ptr::to(&mut RETURN_REGISTER0.code())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/linkage-unittest.cc".p(),
                    164,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LINKAGE_TEST_TEST_FP_LINKAGE_STUB_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_linkage_test_test_fp_linkage_stub_call_test_test_info() {
    *LINKAGE_TEST_TEST_FP_LINKAGE_STUB_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestFPLinkageStubCall".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 143)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-unittest.cc".p(), 143), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-unittest.cc".p(), 143), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTestTestFPLinkageStubCallTest>(TestFactoryImpl::<LinkageTestTestFPLinkageStubCallTest>::new_linkage_test_test_fp_linkage_stub_call_test())).0).release().cast())
    };
}

impl LinkageTestTestFPLinkageStubCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LINKAGE_TEST_TEST_FP_LINKAGE_STUB_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTestTestFPLinkageStubCallTestVtable {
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
