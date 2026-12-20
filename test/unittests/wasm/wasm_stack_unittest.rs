// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-stack-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_exception::Exception;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{String_, String__Utf8Value};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_cc60_bcc60, make_unique_T_712, unique_ptr_ad0a, unique_ptr_c644, unique_ptr_d30c, unique_ptr_e687,
    unique_ptr_fff6, unique_ptr_i8_array,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpLEImpl_i32_i32, CmpNEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_i32_455_c5fa3,
    base_CmpNEImpl_T_T_425_f95b9,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_VectorOf_T_256_260ef;
use crate::src::common::globals::kThrowOnError;
use crate::src::copies::base::logging::CmpGTImpl_u32_i32;
use crate::src::execution::execution::{Execution, execution_message_handling};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::call_site_info::{CallSiteInfo, SerializeCallSiteInfo};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{IsJSError, IsString_Tagged_HeapObject};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSMessageObject, JSReceiver};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::script::Script;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Union_String__Undefined};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_opcodes::{kExprCallFunction, kExprNop, kExprUnreachable};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_run_utils::{
    ManuallyImportedJSFunction, TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase,
    test_execution_tier,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::{CompileRun, WasmExecutionTestBase, wasm_WasmRunner_2f23b};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn PrintStackTrace(isolate: *mut Isolate, stack: Local<StackTrace>) {
    rt::printf(
        c"Stack Trace (length %d):\n".as_ptr(),
        rt::va!(StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stack))),
    );
    let mut i: i32 = 0;
    let e = StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stack));
    while i != e {
        let frame = StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stack), isolate, i as u32);
        let script = StackFrame::GetScriptName(Local::<StackFrame>::op_arrow(&raw const frame));
        let func = StackFrame::GetFunctionName(Local::<StackFrame>::op_arrow(&raw const frame));
        {
            rt::temp!(t_1, String__Utf8Value);
            rt::temp!(t_2, String__Utf8Value);
            rt::printf(
                c"[%d] (%s) %s:%d:%d\n".as_ptr(),
                rt::va!(
                    i,
                    if script.base.base.IsEmpty() {
                        c"<null>".as_ptr()
                    } else {
                        String__Utf8Value::ctor(t_1.p(), isolate, Local::<Value>::new_T_373::<String_>(script));
                        String__Utf8Value::op_deref(t_1.live()) as *const i8
                    },
                    if func.base.base.IsEmpty() {
                        c"<null>".as_ptr()
                    } else {
                        String__Utf8Value::ctor(t_2.p(), isolate, Local::<Value>::new_T_373::<String_>(func));
                        String__Utf8Value::op_deref(t_2.live()) as *const i8
                    },
                    StackFrame::GetLineNumber(Local::<StackFrame>::op_arrow(&raw const frame)),
                    StackFrame::GetColumn(Local::<StackFrame>::op_arrow(&raw const frame))
                ),
            );
        }
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionInfo {
    pub func_name: *const i8,
    /// 1-based
    pub line_nr: i32,
    /// 1-based
    pub column: i32,
}

pub unsafe fn CheckExceptionInfos<const N: usize, const N_2: i32>(
    i_isolate: *mut crate::src::execution::isolate::Isolate,
    exc: DirectHandle<Object>,
    excInfos: *const [ExceptionInfo; N],
) {
    // Check that it's indeed an Error object.
    rt::check!(IsJSError(exc.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsJSError(*exc)");
    let v8_isolate = i_isolate as *mut Isolate;
    // Extract stack frame from the exception.
    let localExc = Utils::ToLocal_DirectHandle_Object(exc);
    let stack = Exception::GetStackTrace(localExc);
    PrintStackTrace(v8_isolate, stack);
    rt::check!(!stack.base.base.IsEmpty(), V8_Fatal, c"!stack.IsEmpty()");
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(N_2, StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stack)));
    rt::check!(_cmp, V8_Fatal, c"N == stack->GetFrameCount()");
    for frameNr in 0..N_2 {
        let frame = StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stack), v8_isolate, frameNr as u32);
        rt::local!(funName, String__Utf8Value);
        String__Utf8Value::ctor(
            funName,
            v8_isolate,
            Local::<Value>::new_T_373::<String_>(StackFrame::GetFunctionName(Local::<StackFrame>::op_arrow(
                &raw const frame,
            ))),
        );
        let _funName = rt::guard(funName);
        let exp_ = (*(excInfos as *const ExceptionInfo).offset(frameNr as isize)).func_name;
        let found_ = String__Utf8Value::op_deref(funName) as *const i8;
        if found_.is_null() || strcmp(exp_, found_) != 0 {
            V8_Fatal(
                c"Check failed: (%s) != (%s) ('%s' vs '%s').".as_ptr(),
                rt::va!(
                    c"excInfos[frameNr].func_name".as_ptr(),
                    c"*funName".as_ptr(),
                    exp_,
                    if !found_.is_null() { found_ } else { c"<null>".as_ptr() }
                ),
            );
        }
        // Line and column are 1-based in v8::StackFrame, just as in ExceptionInfo.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*(excInfos as *const ExceptionInfo).offset(frameNr as isize)).line_nr,
            StackFrame::GetLineNumber(Local::<StackFrame>::op_arrow(&raw const frame)),
        );
        rt::check!(_cmp, V8_Fatal, c"excInfos[frameNr].line_nr == frame->GetLineNumber()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*(excInfos as *const ExceptionInfo).offset(frameNr as isize)).column,
            StackFrame::GetColumn(Local::<StackFrame>::op_arrow(&raw const frame)),
        );
        rt::check!(_cmp, V8_Fatal, c"excInfos[frameNr].column == frame->GetColumn()");
        let scriptSource = StackFrame::GetScriptSource(Local::<StackFrame>::op_arrow(&raw const frame));
        if StackFrame::IsWasm(Local::<StackFrame>::op_arrow(&raw const frame)) {
            rt::check!(scriptSource.base.base.IsEmpty(), V8_Fatal, c"scriptSource.IsEmpty()");
        } else {
            rt::check!(
                Value::IsString(Local::<String_>::op_arrow(&raw const scriptSource) as *const Value),
                V8_Fatal,
                c"scriptSource->IsString()"
            );
        }
    }
    CheckComputeLocation(
        i_isolate,
        exc,
        &raw const (*excInfos)[0],
        StackTrace::GetFrame(Local::<StackTrace>::op_arrow(&raw const stack), v8_isolate, 0),
    );
}

pub unsafe fn CheckComputeLocation(
    i_isolate: *mut crate::src::execution::isolate::Isolate,
    exc: DirectHandle<Object>,
    topLocation: *const ExceptionInfo,
    stackFrame: Local<StackFrame>,
) {
    rt::local!(loc, MessageLocation);
    MessageLocation::ctor(loc);
    rt::check!(
        crate::src::execution::isolate::Isolate::ComputeLocationFromSimpleStackTrace(i_isolate, loc, exc),
        V8_Fatal,
        c"i_isolate->ComputeLocationFromSimpleStackTrace(&loc, exc)"
    );
    rt::printf(
        c"loc start: %d, end: %d\n".as_ptr(),
        rt::va!(MessageLocation::start_pos(loc), MessageLocation::end_pos(loc)),
    );
    let message = DirectHandle::<JSMessageObject>::internal_new_T_674_f08ef(
        crate::src::execution::isolate::Isolate::CreateMessage(i_isolate, exc, std::ptr::null_mut::<MessageLocation>()),
    );
    JSMessageObject::EnsureSourcePositionsAvailable(i_isolate, message);
    rt::printf(
        c"msg start: %d, end: %d, line: %d, col: %d\n".as_ptr(),
        rt::va!(
            JSMessageObject::GetStartPosition(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            JSMessageObject::GetEndPosition(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            JSMessageObject::GetLineNumber(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            JSMessageObject::GetColumnNumber(message.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        ),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        MessageLocation::start_pos(loc),
        JSMessageObject::GetStartPosition(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"loc.start_pos() == message->GetStartPosition()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        MessageLocation::end_pos(loc),
        JSMessageObject::GetEndPosition(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"loc.end_pos() == message->GetEndPosition()");
    // In the message, the line is 1-based, but the column is 0-based.
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        (*topLocation).line_nr,
        JSMessageObject::GetLineNumber(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"topLocation.line_nr == message->GetLineNumber()");
    let _cmp = CmpLEImpl_i32_i32(1, (*topLocation).column);
    rt::check!(_cmp, V8_Fatal, c"1 <= topLocation.column");
    // TODO(szuend): Remove or re-enable the following check once it is decided
    //               whether Script::PositionInfo.column should be the offset
    //               relative to the module or relative to the function.
    // CHECK_EQ(topLocation.column - 1, message->GetColumnNumber());
    let scriptSource = JSMessageObject::GetSource(message.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    rt::check!(IsString_Tagged_HeapObject(scriptSource.base), V8_Fatal, c"IsString(scriptSource)");
    if StackFrame::IsWasm(Local::<StackFrame>::op_arrow(&raw const stackFrame)) {
        let _cmp =
            base_CmpEQImpl_T_i32_455_c5fa3(crate::src::objects::string::String_::length(scriptSource.op_arrow()), 0);
        rt::check!(_cmp, V8_Fatal, c"scriptSource->length() == 0");
    } else {
        let _cmp = CmpGTImpl_u32_i32(crate::src::objects::string::String_::length(scriptSource.op_arrow()), 0);
        rt::check!(_cmp, V8_Fatal, c"scriptSource->length() > 0");
    }
}

/// Call from JS to wasm to JS and throw an Error from JS.
pub unsafe fn RunWasm_CollectDetailedWasmStack_ExplicitThrowFromJs(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::InitIsolateOnce()));
    let source: *const i8 = c"(function js() {\n function a() {\n throw new Error(); };\n a(); })".as_ptr();
    let js_function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
        Utils::OpenDirectHandle_Function_ptr(
            Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(source))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::v_v(), js_function };
    let js_throwing_index: u32 = 0;
    rt::local!(r, wasm_WasmRunner_2f23b<()>);
    wasm_WasmRunner_2f23b::<()>::ctor_ManuallyImportedJSFunction_ptr(r, execution_tier, &mut &raw mut import);
    let _r = rt::guard(r);
    // Add a nop such that we don't always get position 1.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprNop as u8, kExprCallFunction as u8, js_throwing_index as u8] as *const [u8; 3]
                as *const u8,
            __size_: 3,
        },
    );
    let wasm_index_1 = (*WasmRunnerBase::function(r as *mut WasmRunnerBase)).func_index;
    let f2 = WasmRunnerBase::NewFunction_void(r as *mut WasmRunnerBase, c"call_main".as_ptr());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        f2,
        initializer_list::<u8> {
            __begin_: &[kExprCallFunction as u8, wasm_index_1 as u8] as *const [u8; 2] as *const u8,
            __size_: 2,
        },
    );
    let wasm_index_2 = WasmFunctionCompiler::function_index(f2);
    let js_wasm_wrapper =
        TestingModuleBuilder::WrapCode(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index_2);
    let js_trampoline = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
        Utils::OpenDirectHandle_Function_ptr(
            Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(
                c"(function callFn(fn) { fn(); })".as_ptr(),
            ))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let isolate = WasmExecutionTestBase::current_i_isolate();
    crate::src::execution::isolate::Isolate::SetCaptureStackTraceForUncaughtExceptions(
        isolate,
        true,
        10,
        StackTrace::kOverview,
    );
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            Context::global_object(crate::src::execution::isolate::Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let mut maybe_exc = MaybeDirectHandle::<Object>::new();
    let mut args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::new_T_669::<JSFunction>(js_wasm_wrapper)];
    let returnObjMaybe = Execution::TryCall(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(js_trampoline),
        global,
        base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        execution_message_handling::kReport,
        &raw mut maybe_exc,
    );
    rt::check!(returnObjMaybe.is_null(), V8_Fatal, c"returnObjMaybe.is_null()");
    let expected_exceptions: [ExceptionInfo; 5] = [
        /* - */ ExceptionInfo { func_name: c"a".as_ptr(), line_nr: 3, column: 8 },
        /* - */ ExceptionInfo { func_name: c"js".as_ptr(), line_nr: 4, column: 2 },
        /* - */ ExceptionInfo { func_name: c"$main".as_ptr(), line_nr: 1, column: 8 },
        /* - */ ExceptionInfo { func_name: c"$call_main".as_ptr(), line_nr: 1, column: 21 },
        /* - */ ExceptionInfo { func_name: c"callFn".as_ptr(), line_nr: 1, column: 24 },
    ];
    CheckExceptionInfos::<5, 5>(isolate, maybe_exc.ToHandleChecked(), &raw const expected_exceptions);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test),
    pub delete: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test),
    pub SetUp: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test),
    pub TearDown: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test),
    pub TestBody: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test),
    pub Setup: unsafe fn(
        *mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_vtable {
        destroy: WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test::dtor,
        delete: |p0| unsafe {
            WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Call from JS to wasm to JS and throw an Error from JS.
        RunWasm_CollectDetailedWasmStack_ExplicitThrowFromJs(test_execution_tier::kLiftoff);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Call from JS to wasm to JS and throw an Error from JS.
    }
}

pub static WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_test_info_() {
    *WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d30c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_d30c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test>,
                >(TestFactoryImpl::<
                    WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test,
                >::internal_new_92877());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test),
    pub delete: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test),
    pub SetUp: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test),
    pub TearDown: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test),
    pub TestBody: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test),
    pub Setup: unsafe fn(
        *mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_vtable {
        destroy: WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test::dtor,
        delete: |p0| unsafe {
            WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Call from JS to wasm to JS and throw an Error from JS.
        RunWasm_CollectDetailedWasmStack_ExplicitThrowFromJs(test_execution_tier::kTurbofan);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Call from JS to wasm to JS and throw an Error from JS.
    }
}

pub static WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_test_info_() {
    *WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad0a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_ad0a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test>,
                >(TestFactoryImpl::<
                    WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test,
                >::internal_new_ad74f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

/// Trigger a trap in wasm, stack should contain a source url.
pub unsafe fn RunWasm_CollectDetailedWasmStack_WasmUrl(execution_tier: TestExecutionTier) {
    // Create a WasmRunner with stack checks and traps enabled.
    rt::local!(r, wasm_WasmRunner_2f23b<i32>);
    wasm_WasmRunner_2f23b::<i32>::wasm_ctor_mutrtcvoid_i8_array_ref_TestExecutionTier_mutrtcvoid_ref_i8_array_ref_9_8fab4(r, execution_tier, &mut std::ptr::null_mut::<rt::c_void>(), c"main".as_ptr() as *const [i8; 5]);
    let _r = rt::guard(r);
    rt::local!(trap_code, vector_JsType);
    vector_JsType::__Cr_ctor_usize_T_653eb(trap_code, 1, &(kExprUnreachable as u8));
    let _trap_code = rt::guard(trap_code);
    WasmRunnerBase::Build_u8_ptr(
        r as *mut WasmRunnerBase,
        vector_JsType::data(trap_code),
        vector_JsType::data(trap_code).add(vector_JsType::size(trap_code)),
    );
    let f = WasmRunnerBase::NewFunction_i32(r as *mut WasmRunnerBase, c"call_main".as_ptr());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        f,
        initializer_list::<u8> { __begin_: &[kExprCallFunction as u8, 0] as *const [u8; 2] as *const u8, __size_: 2 },
    );
    let wasm_index = WasmFunctionCompiler::function_index(f);
    let js_wasm_wrapper = TestingModuleBuilder::WrapCode(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index);
    let js_trampoline = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
        Utils::OpenDirectHandle_Function_ptr(
            Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(
                c"(function callFn(fn) { fn(); })".as_ptr(),
            ))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let isolate = WasmExecutionTestBase::current_i_isolate();
    crate::src::execution::isolate::Isolate::SetCaptureStackTraceForUncaughtExceptions(
        isolate,
        true,
        10,
        StackTrace::kOverview,
    );
    // Set the wasm script source url.
    let url: *const i8 = c"http://example.com/example.wasm".as_ptr();
    let source_url =
        DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            crate::src::execution::isolate::Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(url),
        ));
    Script::set_source_url(
        WasmModuleObject::script(
            WasmInstanceObject::module_object(
                TestingModuleBuilder::instance_object(WasmRunnerBase::builder(r as *mut WasmRunnerBase))
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            )
            .op_arrow(),
        )
        .op_arrow(),
        Tagged_Union_String__Undefined::internal_new_T_674_418ab::<crate::src::objects::string::String_>(
            source_url.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    // Run the js wrapper.
    let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            Context::global_object(crate::src::execution::isolate::Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let mut maybe_exc = MaybeDirectHandle::<Object>::new();
    let mut args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::new_T_669::<JSFunction>(js_wasm_wrapper)];
    let maybe_return_obj = Execution::TryCall(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(js_trampoline),
        global,
        base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        execution_message_handling::kReport,
        &raw mut maybe_exc,
    );
    rt::check!(maybe_return_obj.is_null(), V8_Fatal, c"maybe_return_obj.is_null()");
    let exception = maybe_exc.ToHandleChecked();
    // Extract stack trace from the exception.
    let stack_trace_object = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        crate::src::execution::isolate::Isolate::GetSimpleStackTrace(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(exception, SourceLocation::CurrentIfDebug()),
        ),
    );
    let _cmp = base_CmpNEImpl_T_T_425_f95b9(
        0,
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            stack_trace_object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0u != stack_trace_object->length().value()");
    let stack_frame = DirectHandle::<CallSiteInfo>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<CallSiteInfo>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                stack_trace_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let maybe_stack_trace_str = SerializeCallSiteInfo(isolate, stack_frame, kThrowOnError);
    rt::check!(!maybe_stack_trace_str.is_null(), V8_Fatal, c"!maybe_stack_trace_str.is_null()");
    let stack_trace_str = maybe_stack_trace_str.ToHandleChecked();
    // Check if the source_url is part of the stack trace.
    let _cmp: bool = {
        rt::temp!(t_2, unique_ptr_i8_array);
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            (*{
                *t_2.p() = crate::src::objects::string::String_::ToCString(
                    stack_trace_str.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    std::ptr::null_mut::<usize>(),
                );
                t_2.live()
            })
            .get(),
            rt::zeroed!(allocator<i8>),
        );
        CmpNEImpl_usize_usize(<basic_string<i8>>::find_i8_ptr_usize_const(t_1.live(), url, 0), usize::MAX)
    };
    rt::check!(_cmp, V8_Fatal, c"std::string(stack_trace_str->ToCString().get()).find(url) != std::string::npos");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test),
    pub delete: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test),
    pub SetUp: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test),
    pub TearDown: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test),
    pub TestBody: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test),
    pub Setup: unsafe fn(
        *mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test_vtable {
        destroy: WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test::dtor,
        delete: |p0| unsafe {
            WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Trigger a trap in wasm, stack should contain a source url.
        RunWasm_CollectDetailedWasmStack_WasmUrl(test_execution_tier::kLiftoff);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Trigger a trap in wasm, stack should contain a source url.
    }
}

pub static WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test_test_info_() {
    *WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c644);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_c644::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test>,
                >(TestFactoryImpl::<
                    WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test,
                >::internal_new_9a26e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test),
    pub delete: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test),
    pub SetUp: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test),
    pub TearDown: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test),
    pub TestBody: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test),
    pub Setup: unsafe fn(
        *mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test_vtable {
        destroy: WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test::dtor,
        delete: |p0| unsafe {
            WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Trigger a trap in wasm, stack should contain a source url.
        RunWasm_CollectDetailedWasmStack_WasmUrl(test_execution_tier::kTurbofan);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Trigger a trap in wasm, stack should contain a source url.
    }
}

pub static WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test_test_info_() {
    *WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e687);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_e687::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test>,
                >(TestFactoryImpl::<
                    WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test,
                >::internal_new_2337c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

/// Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
pub unsafe fn RunWasm_CollectDetailedWasmStack_WasmError(execution_tier: TestExecutionTier) {
    for pos_shift in 0..3i32 {
        // Test a position with 1, 2 or 3 bytes needed to represent it.
        let unreachable_pos: i32 = 1i32.wrapping_shl(8i32.wrapping_mul(pos_shift) as u32);
        // Create a WasmRunner with stack checks and traps enabled.
        rt::local!(r, wasm_WasmRunner_2f23b<i32>);
        wasm_WasmRunner_2f23b::<i32>::wasm_ctor_mutrtcvoid_i8_array_ref_TestExecutionTier_mutrtcvoid_ref_i8_array_ref_9_8fab4(r, execution_tier, &mut std::ptr::null_mut::<rt::c_void>(), c"main".as_ptr() as *const [i8; 5]);
        let _r = rt::guard(r);
        rt::local!(trap_code, vector_JsType);
        vector_JsType::__Cr_ctor_usize_T_653eb(trap_code, unreachable_pos.wrapping_add(1) as usize, &(kExprNop as u8));
        let _trap_code = rt::guard(trap_code);
        *vector_JsType::op_index(trap_code, unreachable_pos as usize) = kExprUnreachable as u8;
        WasmRunnerBase::Build_u8_ptr(
            r as *mut WasmRunnerBase,
            vector_JsType::data(trap_code),
            vector_JsType::data(trap_code).add(vector_JsType::size(trap_code)),
        );
        let wasm_index_1 = (*WasmRunnerBase::function(r as *mut WasmRunnerBase)).func_index;
        let f2 = WasmRunnerBase::NewFunction_i32(r as *mut WasmRunnerBase, c"call_main".as_ptr());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            f2,
            initializer_list::<u8> {
                __begin_: &[kExprCallFunction as u8, 0] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let wasm_index_2 = WasmFunctionCompiler::function_index(f2);
        let js_wasm_wrapper =
            TestingModuleBuilder::WrapCode(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index_2);
        let js_trampoline = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
            Utils::OpenDirectHandle_Function_ptr(
                Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(
                    c"(function callFn(fn) { fn(); })".as_ptr(),
                ))),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let isolate = WasmExecutionTestBase::current_i_isolate();
        crate::src::execution::isolate::Isolate::SetCaptureStackTraceForUncaughtExceptions(
            isolate,
            true,
            10,
            StackTrace::kOverview,
        );
        let global = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::global_object(crate::src::execution::isolate::Isolate::context(isolate).op_arrow()).base.base,
            ),
            isolate,
        );
        let mut maybe_exc = MaybeDirectHandle::<Object>::new();
        let mut args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::new_T_669::<JSFunction>(js_wasm_wrapper)];
        let maybe_return_obj = Execution::TryCall(
            isolate,
            DirectHandle::<Object>::new_T_669::<JSFunction>(js_trampoline),
            global,
            base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            execution_message_handling::kReport,
            &raw mut maybe_exc,
        );
        rt::check!(maybe_return_obj.is_null(), V8_Fatal, c"maybe_return_obj.is_null()");
        let exception = maybe_exc.ToHandleChecked();
        let main_offset = (*TestingModuleBuilder::GetFunctionAt(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            wasm_index_1 as i32,
        ))
        .code
        .offset() as i32;
        let call_main_offset = (*TestingModuleBuilder::GetFunctionAt(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            wasm_index_2 as i32,
        ))
        .code
        .offset() as i32;
        // Column is 1-based, so add 1 for the expected wasm output. Line number
        // is always 1.
        let expected_main_pos = unreachable_pos
            .wrapping_add(main_offset)
            .wrapping_add(RunWasm_CollectDetailedWasmStack_WasmError_kMainLocalsLength)
            .wrapping_add(1);
        let expected_call_main_pos =
            call_main_offset.wrapping_add(RunWasm_CollectDetailedWasmStack_WasmError_kMainLocalsLength).wrapping_add(1);
        let expected_exceptions: [ExceptionInfo; 3] = [
            /* - */ ExceptionInfo { func_name: c"$main".as_ptr(), line_nr: 1, column: expected_main_pos },
            /* - */
            ExceptionInfo { func_name: c"$call_main".as_ptr(), line_nr: 1, column: expected_call_main_pos },
            /* - */ ExceptionInfo { func_name: c"callFn".as_ptr(), line_nr: 1, column: 24 },
        ];
        CheckExceptionInfos::<3, 3>(isolate, exception, &raw const expected_exceptions);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test),
    pub delete: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test),
    pub SetUp: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test),
    pub TearDown: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test),
    pub TestBody: unsafe fn(*mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test),
    pub Setup: unsafe fn(
        *mut WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test_vtable {
        destroy: WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test::dtor,
        delete: |p0| unsafe {
            WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
        RunWasm_CollectDetailedWasmStack_WasmError(test_execution_tier::kLiftoff);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
    }
}

pub static WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test_test_info_() {
    *WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fff6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_CollectDetailedWasmStack_WasmError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                236,
            ),
            unique_ptr_fff6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test>,
                >(TestFactoryImpl::<
                    WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test,
                >::internal_new_6f6d4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test),
    pub delete: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test),
    pub SetUp: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test),
    pub TearDown: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test),
    pub TestBody: unsafe fn(*mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test),
    pub Setup: unsafe fn(
        *mut WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test_vtable {
        destroy: WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test::dtor,
        delete: |p0| unsafe {
            WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
        RunWasm_CollectDetailedWasmStack_WasmError(test_execution_tier::kTurbofan);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
    }
}

pub static WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test_test_info_() {
    *WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cc60_bcc60);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_CollectDetailedWasmStack_WasmError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                236,
            ),
            __Cr_unique_ptr_cc60_bcc60::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test>,
                >(TestFactoryImpl::<
                    WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test,
                >::internal_new_ba7ae());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub const RunWasm_CollectDetailedWasmStack_WasmError_kMainLocalsLength: i32 = 1;
