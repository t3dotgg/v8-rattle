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
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::{Script, ScriptCompiler, ScriptCompiler_CompilationDetails};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0030, unique_ptr_5b8b, unique_ptr_7dc2, unique_ptr_b6e2, unique_ptr_bbc5,
    unique_ptr_ed8e,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::codegen::x64::register_x64::kReturnRegister0;
use crate::src::common::globals::{NOT_NATIVES_CODE, allocation_type, stub_call_mode};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithNativeContextAndZone;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin,
    WithInternalIsolateMixin, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_ba823,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn CompileRun(isolate: *mut Isolate, source: *const i8) -> Local<Value> {
    let context = Isolate::GetCurrentContext(isolate);
    let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
        context,
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, source, new_string_type::kNormal, -1)),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script), context))
}

pub static dummy_operator: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_dummy_operator() {
    Operator::ctor(
        dummy_operator.p(),
        IrOpcode::kParameter as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoWrite),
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
pub unsafe fn Compile(
    isolate: *mut crate::src::execution::isolate::Isolate,
    source: basic_string_view<i8, char_traits_i8>,
) -> Handle<JSFunction> {
    let source_code = Factory::NewStringFromUtf8(
        crate::src::execution::isolate::Isolate::factory(isolate),
        source,
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    let mut compilation_details = ScriptCompiler_CompilationDetails::new();
    let shared = Compiler::GetSharedFunctionInfoForScript(
        isolate,
        source_code,
        &ScriptDetails::new(),
        ScriptCompiler::kNoCompileOptions,
        ScriptCompiler::kNoCacheNoReason,
        NOT_NATIVES_CODE,
        &raw mut compilation_details,
    )
    .ToHandleChecked();
    {
        rt::local!(t_1, Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            t_1,
            isolate,
            shared,
            DirectHandle::<Context>::internal_new_T_674_84c5b::<NativeContext>(
                crate::src::execution::isolate::Isolate::native_context(isolate),
            ),
        );
        Factory_JSFunctionBuilder::Build(t_1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTest_TestLinkageCreate_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTest_TestLinkageCreate_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTest_TestLinkageCreate_Test),
    pub delete: unsafe fn(*mut LinkageTest_TestLinkageCreate_Test),
    pub SetUp: unsafe fn(*mut LinkageTest_TestLinkageCreate_Test),
    pub TearDown: unsafe fn(*mut LinkageTest_TestLinkageCreate_Test),
    pub TestBody: unsafe fn(*mut LinkageTest_TestLinkageCreate_Test),
    pub Setup: unsafe fn(*mut LinkageTest_TestLinkageCreate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTest_TestLinkageCreate_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTest_TestLinkageCreate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTest_TestLinkageCreate_Test_vtable {
        destroy: LinkageTest_TestLinkageCreate_Test::dtor,
        delete: |p0| unsafe {
            LinkageTest_TestLinkageCreate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTest_TestLinkageCreate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTest_TestLinkageCreate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTest_TestLinkageCreate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = Compile(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a + b".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        );
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__ac288(
            info,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            shared,
            function,
            code_kind::TURBOFAN_JS,
        );
        let _info = rt::guard(info);
        let call_descriptor = Linkage::ComputeIncoming(OptimizedCompilationInfo::zone(info), info);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_ba823::<CallDescriptor>(
                &raw mut gtest_ar,
                c"call_descriptor".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const call_descriptor,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }
}

pub static LinkageTest_TestLinkageCreate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTest_TestLinkageCreate_Test_test_info_() {
    *LinkageTest_TestLinkageCreate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7dc2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestLinkageCreate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                67,
            ),
            unique_ptr_7dc2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LinkageTest_TestLinkageCreate_Test>>(TestFactoryImpl::<
                    LinkageTest_TestLinkageCreate_Test,
                >::internal_new_6c990(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTest_TestLinkageCreate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTest_TestLinkageJSFunctionIncoming_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTest_TestLinkageJSFunctionIncoming_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTest_TestLinkageJSFunctionIncoming_Test),
    pub delete: unsafe fn(*mut LinkageTest_TestLinkageJSFunctionIncoming_Test),
    pub SetUp: unsafe fn(*mut LinkageTest_TestLinkageJSFunctionIncoming_Test),
    pub TearDown: unsafe fn(*mut LinkageTest_TestLinkageJSFunctionIncoming_Test),
    pub TestBody: unsafe fn(*mut LinkageTest_TestLinkageJSFunctionIncoming_Test),
    pub Setup:
        unsafe fn(*mut LinkageTest_TestLinkageJSFunctionIncoming_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTest_TestLinkageJSFunctionIncoming_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTest_TestLinkageJSFunctionIncoming_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTest_TestLinkageJSFunctionIncoming_Test_vtable {
        destroy: LinkageTest_TestLinkageJSFunctionIncoming_Test::dtor,
        delete: |p0| unsafe {
            LinkageTest_TestLinkageJSFunctionIncoming_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTest_TestLinkageJSFunctionIncoming_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTest_TestLinkageJSFunctionIncoming_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTest_TestLinkageJSFunctionIncoming_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for index in 0..4usize {
            let source = *__Cr_array_b7f31::<*const i8, 4>::op_index_const(
                LinkageTest_TestLinkageJSFunctionIncoming_Test_TestBody_sources.p(),
                index,
            );
            let function = internal_Cast_T_SourceLocation_520_d4b93::<JSReceiver, JSFunction>(
                Utils::OpenHandle_Function_ptr(
                    Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(
                        <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
                            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
                        ),
                        source,
                    ))),
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
                JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()),
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
            );
            rt::local!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__ac288(
                info,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                shared,
                function,
                code_kind::TURBOFAN_JS,
            );
            let _info = rt::guard(info);
            let call_descriptor = Linkage::ComputeIncoming(OptimizedCompilationInfo::zone(info), info);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_ba823::<CallDescriptor>(
                    &raw mut gtest_ar,
                    c"call_descriptor".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const call_descriptor,
                    &std::ptr::null_mut::<rt::c_void>(),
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
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            87,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"static_cast<int>(1 + index)".as_ptr(),
                    c"static_cast<int>(call_descriptor->JSParameterCount())".as_ptr(),
                    &(1usize.wrapping_add(index) as i32),
                    &(CallDescriptor::JSParameterCount(call_descriptor) as i32),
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
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            90,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"1".as_ptr(),
                    c"static_cast<int>(call_descriptor->ReturnCount())".as_ptr(),
                    &1,
                    &(CallDescriptor::ReturnCount(call_descriptor) as i32),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            91,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Property_Flags_Property_u8(
                    &raw mut gtest_ar,
                    c"Operator::kNoProperties".as_ptr(),
                    c"call_descriptor->properties()".as_ptr(),
                    &Operator::kNoProperties,
                    &CallDescriptor::properties(call_descriptor),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            92,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(CallDescriptor::IsJSFunctionCall(call_descriptor)),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, basic_string<i8>);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                                __size_: 49,
                                _of: std::marker::PhantomData,
                            },
                            93,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"call_descriptor->IsJSFunctionCall()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
    }
}

pub static LinkageTest_TestLinkageJSFunctionIncoming_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTest_TestLinkageJSFunctionIncoming_Test_test_info_() {
    *LinkageTest_TestLinkageJSFunctionIncoming_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bbc5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestLinkageJSFunctionIncoming".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                76,
            ),
            unique_ptr_bbc5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LinkageTest_TestLinkageJSFunctionIncoming_Test>>(
                    TestFactoryImpl::<LinkageTest_TestLinkageJSFunctionIncoming_Test>::internal_new_cfa51(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTest_TestLinkageJSFunctionIncoming_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }
}

pub static LinkageTest_TestLinkageJSFunctionIncoming_Test_TestBody_sources: rt::Const<__Cr_array_b7f31<*const i8, 4>> =
    rt::Const::new(__Cr_array_b7f31::<*const i8, 4> {
        __elems_: [
            c"(function() { })".as_ptr(),
            c"(function(a) { })".as_ptr(),
            c"(function(a,b) { })".as_ptr(),
            c"(function(a,b,c) { })".as_ptr(),
        ],
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTest_TestLinkageJSCall_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTest_TestLinkageJSCall_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTest_TestLinkageJSCall_Test),
    pub delete: unsafe fn(*mut LinkageTest_TestLinkageJSCall_Test),
    pub SetUp: unsafe fn(*mut LinkageTest_TestLinkageJSCall_Test),
    pub TearDown: unsafe fn(*mut LinkageTest_TestLinkageJSCall_Test),
    pub TestBody: unsafe fn(*mut LinkageTest_TestLinkageJSCall_Test),
    pub Setup: unsafe fn(*mut LinkageTest_TestLinkageJSCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTest_TestLinkageJSCall_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTest_TestLinkageJSCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTest_TestLinkageJSCall_Test_vtable {
        destroy: LinkageTest_TestLinkageJSCall_Test::dtor,
        delete: |p0| unsafe {
            LinkageTest_TestLinkageJSCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTest_TestLinkageJSCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTest_TestLinkageJSCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTest_TestLinkageJSCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = Compile(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a + c".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        );
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__ac288(
            info,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            shared,
            function,
            code_kind::TURBOFAN_JS,
        );
        let _info = rt::guard(info);
        // Test parameter counts from 0 to 10
        for param_count in rt::values(
            __Cr_array_b7f31::<i32, 11>::begin_const(LinkageTest_TestLinkageJSCall_Test_TestBody_param_counts.p()).__i_,
            __Cr_array_b7f31::<i32, 11>::end_const(LinkageTest_TestLinkageJSCall_Test_TestBody_param_counts.p()).__i_,
        ) {
            let call_descriptor = Linkage::GetJSCallDescriptor(
                OptimizedCompilationInfo::zone(info),
                false,
                param_count,
                <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags),
                <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_ba823::<CallDescriptor>(
                    &raw mut gtest_ar,
                    c"call_descriptor".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const call_descriptor,
                    &std::ptr::null_mut::<rt::c_void>(),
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
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            109,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"param_count".as_ptr(),
                    c"static_cast<int>(call_descriptor->JSParameterCount())".as_ptr(),
                    &raw const param_count,
                    &(CallDescriptor::JSParameterCount(call_descriptor) as i32),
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
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            111,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"1".as_ptr(),
                    c"static_cast<int>(call_descriptor->ReturnCount())".as_ptr(),
                    &1,
                    &(CallDescriptor::ReturnCount(call_descriptor) as i32),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            112,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Property_Flags_Property_u8(
                    &raw mut gtest_ar,
                    c"Operator::kNoProperties".as_ptr(),
                    c"call_descriptor->properties()".as_ptr(),
                    &Operator::kNoProperties,
                    &CallDescriptor::properties(call_descriptor),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            113,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(CallDescriptor::IsJSFunctionCall(call_descriptor)),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_16, basic_string<i8>);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                                __size_: 49,
                                _of: std::marker::PhantomData,
                            },
                            114,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"call_descriptor->IsJSFunctionCall()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_16.live()
                            }),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
    }
}

pub static LinkageTest_TestLinkageJSCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTest_TestLinkageJSCall_Test_test_info_() {
    *LinkageTest_TestLinkageJSCall_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6e2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestLinkageJSCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_b6e2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LinkageTest_TestLinkageJSCall_Test>>(TestFactoryImpl::<
                    LinkageTest_TestLinkageJSCall_Test,
                >::internal_new_7fa7a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTest_TestLinkageJSCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }
}

/// Test parameter counts from 0 to 10
pub static LinkageTest_TestLinkageJSCall_Test_TestBody_param_counts: rt::Const<__Cr_array_b7f31<i32, 11>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 11> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10] });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTest_TestLinkageRuntimeCall_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTest_TestLinkageRuntimeCall_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTest_TestLinkageRuntimeCall_Test),
    pub delete: unsafe fn(*mut LinkageTest_TestLinkageRuntimeCall_Test),
    pub SetUp: unsafe fn(*mut LinkageTest_TestLinkageRuntimeCall_Test),
    pub TearDown: unsafe fn(*mut LinkageTest_TestLinkageRuntimeCall_Test),
    pub TestBody: unsafe fn(*mut LinkageTest_TestLinkageRuntimeCall_Test),
    pub Setup: unsafe fn(*mut LinkageTest_TestLinkageRuntimeCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTest_TestLinkageRuntimeCall_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTest_TestLinkageRuntimeCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTest_TestLinkageRuntimeCall_Test_vtable {
        destroy: LinkageTest_TestLinkageRuntimeCall_Test::dtor,
        delete: |p0| unsafe {
            LinkageTest_TestLinkageRuntimeCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTest_TestLinkageRuntimeCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTest_TestLinkageRuntimeCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTest_TestLinkageRuntimeCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // TODO(titzer): test linkage creation for outgoing runtime calls.
    }
}

pub static LinkageTest_TestLinkageRuntimeCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTest_TestLinkageRuntimeCall_Test_test_info_() {
    *LinkageTest_TestLinkageRuntimeCall_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_0030);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestLinkageRuntimeCall".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TestWithNativeContextAndZone(),
                SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                    118,
                ),
                SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                    118,
                ),
                unique_ptr_0030::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LinkageTest_TestLinkageRuntimeCall_Test>>(
                        TestFactoryImpl::<LinkageTest_TestLinkageRuntimeCall_Test>::internal_new_5bedc(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LinkageTest_TestLinkageRuntimeCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTest_TestLinkageStubCall_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTest_TestLinkageStubCall_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTest_TestLinkageStubCall_Test),
    pub delete: unsafe fn(*mut LinkageTest_TestLinkageStubCall_Test),
    pub SetUp: unsafe fn(*mut LinkageTest_TestLinkageStubCall_Test),
    pub TearDown: unsafe fn(*mut LinkageTest_TestLinkageStubCall_Test),
    pub TestBody: unsafe fn(*mut LinkageTest_TestLinkageStubCall_Test),
    pub Setup: unsafe fn(*mut LinkageTest_TestLinkageStubCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTest_TestLinkageStubCall_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTest_TestLinkageStubCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTest_TestLinkageStubCall_Test_vtable {
        destroy: LinkageTest_TestLinkageStubCall_Test::dtor,
        delete: |p0| unsafe {
            LinkageTest_TestLinkageStubCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTest_TestLinkageStubCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTest_TestLinkageStubCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTest_TestLinkageStubCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // TODO(bbudge) Add tests for FP registers.
        let isolate_ptr = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>);
        rt::local!(zone, Zone);
        Zone::ctor(zone, crate::src::execution::isolate::Isolate::allocator(isolate_ptr), c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let callable = Builtins::CallableFor(isolate_ptr, builtin::ToNumber);
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::ctor(
            info,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"test".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            zone,
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        let _info = rt::guard(info);
        let call_descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &callable.descriptor(),
            0,
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_ba823::<CallDescriptor>(
                &raw mut gtest_ar,
                c"call_descriptor".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const call_descriptor,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"static_cast<int>(call_descriptor->ParameterSlotCount())".as_ptr(),
                &0,
                &(CallDescriptor::ParameterSlotCount(call_descriptor) as i32),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"static_cast<int>(call_descriptor->ReturnCount())".as_ptr(),
                &1,
                &(CallDescriptor::ReturnCount(call_descriptor) as i32),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Property_Flags_Property_u8(
                &raw mut gtest_ar,
                c"Operator::kNoProperties".as_ptr(),
                c"call_descriptor->properties()".as_ptr(),
                &Operator::kNoProperties,
                &CallDescriptor::properties(call_descriptor),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::IsJSFunctionCall(call_descriptor)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_descriptor->IsJSFunctionCall()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MachineType_MachineType(
                &raw mut gtest_ar,
                c"call_descriptor->GetParameterType(0)".as_ptr(),
                c"MachineType::AnyTagged()".as_ptr(),
                &CallDescriptor::GetParameterType(call_descriptor, 0),
                &MachineType::AnyTagged(),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MachineType_MachineType(
                &raw mut gtest_ar,
                c"call_descriptor->GetReturnType(0)".as_ptr(),
                c"MachineType::AnyTagged()".as_ptr(),
                &CallDescriptor::GetReturnType(call_descriptor, 0),
                &MachineType::AnyTagged(),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        // TODO(titzer): test linkage creation for outgoing stub calls.
    }
}

pub static LinkageTest_TestLinkageStubCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTest_TestLinkageStubCall_Test_test_info_() {
    *LinkageTest_TestLinkageStubCall_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b8b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestLinkageStubCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                122,
            ),
            unique_ptr_5b8b::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LinkageTest_TestLinkageStubCall_Test>>(TestFactoryImpl::<
                        LinkageTest_TestLinkageStubCall_Test,
                    >::internal_new_1c049(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTest_TestLinkageStubCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTest_TestFPLinkageStubCall_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTest_TestFPLinkageStubCall_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTest_TestFPLinkageStubCall_Test),
    pub delete: unsafe fn(*mut LinkageTest_TestFPLinkageStubCall_Test),
    pub SetUp: unsafe fn(*mut LinkageTest_TestFPLinkageStubCall_Test),
    pub TearDown: unsafe fn(*mut LinkageTest_TestFPLinkageStubCall_Test),
    pub TestBody: unsafe fn(*mut LinkageTest_TestFPLinkageStubCall_Test),
    pub Setup: unsafe fn(*mut LinkageTest_TestFPLinkageStubCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTest_TestFPLinkageStubCall_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTest_TestFPLinkageStubCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTest_TestFPLinkageStubCall_Test_vtable {
        destroy: LinkageTest_TestFPLinkageStubCall_Test::dtor,
        delete: |p0| unsafe {
            LinkageTest_TestFPLinkageStubCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTest_TestFPLinkageStubCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTest_TestFPLinkageStubCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTest_TestFPLinkageStubCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate_ptr = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>);
        rt::local!(zone, Zone);
        Zone::ctor(zone, crate::src::execution::isolate::Isolate::allocator(isolate_ptr), c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let callable = Builtins::CallableFor(isolate_ptr, builtin::WasmFloat64ToNumber);
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::ctor(
            info,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"test".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            zone,
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        let _info = rt::guard(info);
        let call_descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &callable.descriptor(),
            0,
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_ba823::<CallDescriptor>(
                &raw mut gtest_ar,
                c"call_descriptor".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const call_descriptor,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"static_cast<int>(call_descriptor->ParameterSlotCount())".as_ptr(),
                &0,
                &(CallDescriptor::ParameterSlotCount(call_descriptor) as i32),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"static_cast<int>(call_descriptor->ParameterCount())".as_ptr(),
                &1,
                &(CallDescriptor::ParameterCount(call_descriptor) as i32),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"static_cast<int>(call_descriptor->ReturnCount())".as_ptr(),
                &1,
                &(CallDescriptor::ReturnCount(call_descriptor) as i32),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Property_Flags_Property_u8(
                &raw mut gtest_ar,
                c"Operator::kNoProperties".as_ptr(),
                c"call_descriptor->properties()".as_ptr(),
                &Operator::kNoProperties,
                &CallDescriptor::properties(call_descriptor),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::IsJSFunctionCall(call_descriptor)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_descriptor->IsJSFunctionCall()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MachineType_MachineType(
                &raw mut gtest_ar,
                c"call_descriptor->GetInputType(1)".as_ptr(),
                c"MachineType::Float64()".as_ptr(),
                &CallDescriptor::GetInputType(call_descriptor, 1),
                &MachineType::Float64(),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    CallDescriptor::GetInputLocation(call_descriptor, 1).IsRegister(),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_descriptor->GetInputLocation(1).IsRegister()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MachineType_MachineType(
                &raw mut gtest_ar,
                c"call_descriptor->GetReturnType(0)".as_ptr(),
                c"MachineType::AnyTagged()".as_ptr(),
                &CallDescriptor::GetReturnType(call_descriptor, 0),
                &MachineType::AnyTagged(),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    CallDescriptor::GetReturnLocation(call_descriptor, 0).IsRegister(),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_descriptor->GetReturnLocation(0).IsRegister()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_128fc(
                &raw mut gtest_ar,
                c"call_descriptor->GetReturnLocation(0).GetLocation()".as_ptr(),
                c"kReturnRegister0.code()".as_ptr(),
                &CallDescriptor::GetReturnLocation(call_descriptor, 0).GetLocation(),
                &kReturnRegister0.base.code(),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
    }
}

pub static LinkageTest_TestFPLinkageStubCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTest_TestFPLinkageStubCall_Test_test_info_() {
    *LinkageTest_TestFPLinkageStubCall_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ed8e);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestFPLinkageStubCall".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_TestWithNativeContextAndZone(),
                SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                    143,
                ),
                SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/linkage-unittest.cc".as_ptr(),
                    143,
                ),
                unique_ptr_ed8e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LinkageTest_TestFPLinkageStubCall_Test>>(
                        TestFactoryImpl::<LinkageTest_TestFPLinkageStubCall_Test>::internal_new_3e235(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LinkageTest_TestFPLinkageStubCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }
}
