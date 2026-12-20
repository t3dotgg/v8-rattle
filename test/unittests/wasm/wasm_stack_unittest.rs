// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-stack-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_exception::Exception;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Function, Local_StackFrame, Local_StackTrace, Local_String_, Local_Value};
use crate::include::v8_primitive::String__Utf8Value;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpLEImpl_i32_i32, CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69;
use crate::src::common::globals::kThrowOnError;
use crate::src::copies::base::logging::{CmpEQImpl_u32_i32, CmpGTImpl_u32_i32, CmpNEImpl_u32_u32};
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::copies::lib::initializer_list::initializer_list_const_u8;
use crate::src::execution::execution::{Execution, execution_message_handling};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_CallSiteInfo, DirectHandle_FixedArray, DirectHandle_JSMessageObject, DirectHandle_Object,
    DirectHandle_String_, HandleScope,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_Object;
use crate::src::heap::factory::Factory;
use crate::src::objects::call_site_info::SerializeCallSiteInfo;
use crate::src::objects::casting::{
    Cast_CallSiteInfo_Object_Tagged, Cast_JSFunction_d281, Cast_JSReceiver_Object_DirectHandle,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{IsJSError, IsString_Tagged_HeapObject};
use crate::src::objects::js_objects::JSMessageObject;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::script::Script;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Union_String__Undefined};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_opcodes::{kExprCallFunction, kExprNop, kExprUnreachable};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_run_utils::{
    ManuallyImportedJSFunction, TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase,
    test_execution_tier,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_39c1_712_d39c1, __Cr_unique_ptr_cc60_bcc60, make_unique_0e88, make_unique_23c9, make_unique_8323,
    make_unique_9039, make_unique_de04, unique_ptr_ad0a, unique_ptr_c644, unique_ptr_d30c, unique_ptr_e687,
    unique_ptr_fff6,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, SuiteApiResolver_WasmExecutionTestBase,
};
use crate::test_::unittests::wasm::wasm_runner::{CompileRun, WasmExecutionTestBase, WasmRunner_i32, WasmRunner_void};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn PrintStackTrace(isolate: *mut Isolate, stack: Local_StackTrace) {
    rt::printf(
        c"Stack Trace (length %d):\n".as_ptr(),
        rt::va!(StackTrace::GetFrameCount(Local_StackTrace::op_arrow(&raw const stack))),
    );
    let mut i: i32 = 0;
    let e = StackTrace::GetFrameCount(Local_StackTrace::op_arrow(&raw const stack));
    while i != e {
        let frame = StackTrace::GetFrame(Local_StackTrace::op_arrow(&raw const stack), isolate, i as u32);
        let script = StackFrame::GetScriptName(Local_StackFrame::op_arrow(&raw const frame));
        let func = StackFrame::GetFunctionName(Local_StackFrame::op_arrow(&raw const frame));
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
                        String__Utf8Value::ctor(t_1.p(), isolate, Local_Value::new_String_(script));
                        String__Utf8Value::op_deref(t_1.live()) as *const i8
                    },
                    if func.base.base.IsEmpty() {
                        c"<null>".as_ptr()
                    } else {
                        String__Utf8Value::ctor(t_2.p(), isolate, Local_Value::new_String_(func));
                        String__Utf8Value::op_deref(t_2.live()) as *const i8
                    },
                    StackFrame::GetLineNumber(Local_StackFrame::op_arrow(&raw const frame)),
                    StackFrame::GetColumn(Local_StackFrame::op_arrow(&raw const frame))
                ),
            )
        };
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionInfo {
    pub func_name: *const i8,
    pub line_nr: i32,
    pub column: i32,
}

pub unsafe fn CheckExceptionInfos_3(
    i_isolate: *mut crate::src::execution::isolate::Isolate,
    exc: DirectHandle_Object,
    excInfos: *const [ExceptionInfo; 3],
) {
    rt::check!(IsJSError(exc.op_deref()), V8_Fatal, c"IsJSError(*exc)");
    let v8_isolate = i_isolate as *mut Isolate;
    // Extract stack frame from the exception.
    let localExc = Utils::ToLocal_DirectHandle_Object(exc);
    let stack = Exception::GetStackTrace(localExc);
    PrintStackTrace(v8_isolate, stack);
    rt::check!(!stack.base.base.IsEmpty(), V8_Fatal, c"!stack.IsEmpty()");
    let _cmp = CmpEQImpl_i32_i32(3, StackTrace::GetFrameCount(Local_StackTrace::op_arrow(&raw const stack)));
    rt::check!(_cmp, V8_Fatal, c"N == stack->GetFrameCount()");
    for frameNr in 0..3i32 {
        let frame = StackTrace::GetFrame(Local_StackTrace::op_arrow(&raw const stack), v8_isolate, frameNr as u32);
        let mut funName = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(
            &raw mut funName,
            v8_isolate,
            Local_Value::new_String_(StackFrame::GetFunctionName(Local_StackFrame::op_arrow(&raw const frame))),
        );
        let _funName = rt::guard(&raw mut funName);
        let exp_ = (*(excInfos as *const ExceptionInfo).offset(frameNr as isize)).func_name;
        let found_ = String__Utf8Value::op_deref(&raw mut funName) as *const i8;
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
        let _cmp = CmpEQImpl_i32_i32(
            (*(excInfos as *const ExceptionInfo).offset(frameNr as isize)).line_nr,
            StackFrame::GetLineNumber(Local_StackFrame::op_arrow(&raw const frame)),
        );
        rt::check!(_cmp, V8_Fatal, c"excInfos[frameNr].line_nr == frame->GetLineNumber()");
        let _cmp = CmpEQImpl_i32_i32(
            (*(excInfos as *const ExceptionInfo).offset(frameNr as isize)).column,
            StackFrame::GetColumn(Local_StackFrame::op_arrow(&raw const frame)),
        );
        rt::check!(_cmp, V8_Fatal, c"excInfos[frameNr].column == frame->GetColumn()");
        let scriptSource = StackFrame::GetScriptSource(Local_StackFrame::op_arrow(&raw const frame));
        if StackFrame::IsWasm(Local_StackFrame::op_arrow(&raw const frame)) {
            rt::check!(scriptSource.base.base.IsEmpty(), V8_Fatal, c"scriptSource.IsEmpty()");
        } else {
            rt::check!(
                Value::IsString(Local_String_::op_arrow(&raw const scriptSource) as *const Value),
                V8_Fatal,
                c"scriptSource->IsString()"
            );
        }
    }
    CheckComputeLocation(
        i_isolate,
        exc,
        &raw const (*excInfos)[0],
        StackTrace::GetFrame(Local_StackTrace::op_arrow(&raw const stack), v8_isolate, 0),
    );
}

pub unsafe fn CheckExceptionInfos_5(
    i_isolate: *mut crate::src::execution::isolate::Isolate,
    exc: DirectHandle_Object,
    excInfos: *const [ExceptionInfo; 5],
) {
    rt::check!(IsJSError(exc.op_deref()), V8_Fatal, c"IsJSError(*exc)");
    let v8_isolate = i_isolate as *mut Isolate;
    // Extract stack frame from the exception.
    let localExc = Utils::ToLocal_DirectHandle_Object(exc);
    let stack = Exception::GetStackTrace(localExc);
    PrintStackTrace(v8_isolate, stack);
    rt::check!(!stack.base.base.IsEmpty(), V8_Fatal, c"!stack.IsEmpty()");
    let _cmp = CmpEQImpl_i32_i32(5, StackTrace::GetFrameCount(Local_StackTrace::op_arrow(&raw const stack)));
    rt::check!(_cmp, V8_Fatal, c"N == stack->GetFrameCount()");
    for frameNr in 0..5i32 {
        let frame = StackTrace::GetFrame(Local_StackTrace::op_arrow(&raw const stack), v8_isolate, frameNr as u32);
        let mut funName = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(
            &raw mut funName,
            v8_isolate,
            Local_Value::new_String_(StackFrame::GetFunctionName(Local_StackFrame::op_arrow(&raw const frame))),
        );
        let _funName = rt::guard(&raw mut funName);
        let exp_ = (*(excInfos as *const ExceptionInfo).offset(frameNr as isize)).func_name;
        let found_ = String__Utf8Value::op_deref(&raw mut funName) as *const i8;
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
        let _cmp = CmpEQImpl_i32_i32(
            (*(excInfos as *const ExceptionInfo).offset(frameNr as isize)).line_nr,
            StackFrame::GetLineNumber(Local_StackFrame::op_arrow(&raw const frame)),
        );
        rt::check!(_cmp, V8_Fatal, c"excInfos[frameNr].line_nr == frame->GetLineNumber()");
        let _cmp = CmpEQImpl_i32_i32(
            (*(excInfos as *const ExceptionInfo).offset(frameNr as isize)).column,
            StackFrame::GetColumn(Local_StackFrame::op_arrow(&raw const frame)),
        );
        rt::check!(_cmp, V8_Fatal, c"excInfos[frameNr].column == frame->GetColumn()");
        let scriptSource = StackFrame::GetScriptSource(Local_StackFrame::op_arrow(&raw const frame));
        if StackFrame::IsWasm(Local_StackFrame::op_arrow(&raw const frame)) {
            rt::check!(scriptSource.base.base.IsEmpty(), V8_Fatal, c"scriptSource.IsEmpty()");
        } else {
            rt::check!(
                Value::IsString(Local_String_::op_arrow(&raw const scriptSource) as *const Value),
                V8_Fatal,
                c"scriptSource->IsString()"
            );
        }
    }
    CheckComputeLocation(
        i_isolate,
        exc,
        &raw const (*excInfos)[0],
        StackTrace::GetFrame(Local_StackTrace::op_arrow(&raw const stack), v8_isolate, 0),
    );
}

pub unsafe fn CheckComputeLocation(
    i_isolate: *mut crate::src::execution::isolate::Isolate,
    exc: DirectHandle_Object,
    topLocation: *const ExceptionInfo,
    stackFrame: Local_StackFrame,
) {
    let mut loc = rt::room!(MessageLocation);
    MessageLocation::ctor(&raw mut loc);
    rt::check!(
        crate::src::execution::isolate::Isolate::ComputeLocationFromSimpleStackTrace(i_isolate, &raw mut loc, exc),
        V8_Fatal,
        c"i_isolate->ComputeLocationFromSimpleStackTrace(&loc, exc)"
    );
    rt::printf(
        c"loc start: %d, end: %d\n".as_ptr(),
        rt::va!(MessageLocation::start_pos(&raw const loc), MessageLocation::end_pos(&raw const loc)),
    );
    let message = DirectHandle_JSMessageObject::new_JSMessageObject(
        crate::src::execution::isolate::Isolate::CreateMessage(i_isolate, exc, std::ptr::null_mut::<MessageLocation>()),
    );
    JSMessageObject::EnsureSourcePositionsAvailable(i_isolate, message);
    rt::printf(
        c"msg start: %d, end: %d, line: %d, col: %d\n".as_ptr(),
        rt::va!(
            JSMessageObject::GetStartPosition(message.op_arrow().op_arrow().op_arrow()),
            JSMessageObject::GetEndPosition(message.op_arrow().op_arrow().op_arrow()),
            JSMessageObject::GetLineNumber(message.op_arrow().op_arrow().op_arrow()),
            JSMessageObject::GetColumnNumber(message.op_arrow().op_arrow().op_arrow())
        ),
    );
    let _cmp = CmpEQImpl_i32_i32(
        MessageLocation::start_pos(&raw const loc),
        JSMessageObject::GetStartPosition(message.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"loc.start_pos() == message->GetStartPosition()");
    let _cmp = CmpEQImpl_i32_i32(
        MessageLocation::end_pos(&raw const loc),
        JSMessageObject::GetEndPosition(message.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"loc.end_pos() == message->GetEndPosition()");
    let _cmp = CmpEQImpl_i32_i32(
        (*topLocation).line_nr,
        JSMessageObject::GetLineNumber(message.op_arrow().op_arrow().op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"topLocation.line_nr == message->GetLineNumber()");
    let _cmp = CmpLEImpl_i32_i32(1, (*topLocation).column);
    rt::check!(_cmp, V8_Fatal, c"1 <= topLocation.column");
    // TODO(szuend): Remove or re-enable the following check once it is decided
    //               whether Script::PositionInfo.column should be the offset
    //               relative to the module or relative to the function.
    // CHECK_EQ(topLocation.column - 1, message->GetColumnNumber());
    let scriptSource = JSMessageObject::GetSource(message.op_arrow().op_arrow().op_arrow());
    rt::check!(IsString_Tagged_HeapObject(scriptSource.base), V8_Fatal, c"IsString(scriptSource)");
    if StackFrame::IsWasm(Local_StackFrame::op_arrow(&raw const stackFrame)) {
        let _cmp = CmpEQImpl_u32_i32(String_::length(scriptSource.op_arrow()), 0);
        rt::check!(_cmp, V8_Fatal, c"scriptSource->length() == 0");
    } else {
        let _cmp = CmpGTImpl_u32_i32(String_::length(scriptSource.op_arrow()), 0);
        rt::check!(_cmp, V8_Fatal, c"scriptSource->length() > 0");
    }
}

pub unsafe fn RunWasm_CollectDetailedWasmStack_ExplicitThrowFromJs(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::InitIsolateOnce()));
    let source: *const i8 = c"(function js() {\n function a() {\n throw new Error(); };\n a(); })".as_ptr();
    let js_function = Cast_JSFunction_d281(
        Utils::OpenDirectHandle_Function_ptr(
            Local_Function::op_deref(&Local_Function::Cast_Value(CompileRun(source))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::v_v(), js_function };
    let js_throwing_index: u32 = 0;
    rt::large!(r, WasmRunner_void);
    WasmRunner_void::ctor_ManuallyImportedJSFunction_ptr(r, execution_tier, &mut &raw mut import);
    let _r = rt::guard(r);
    // Add a nop such that we don't always get position 1.
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[kExprNop as u8, kExprCallFunction as u8, js_throwing_index as u8] as *const [u8; 3]
                as *const u8,
            __size_: 3,
        },
    );
    let wasm_index_1 = (*WasmRunnerBase::function(r as *mut WasmRunnerBase)).func_index;
    let f2: *mut WasmFunctionCompiler =
        WasmRunnerBase::NewFunction_void(r as *mut WasmRunnerBase, c"call_main".as_ptr());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        f2,
        initializer_list_const_u8 {
            __begin_: &[kExprCallFunction as u8, wasm_index_1 as u8] as *const [u8; 2] as *const u8,
            __size_: 2,
        },
    );
    let wasm_index_2 = WasmFunctionCompiler::function_index(f2);
    let js_wasm_wrapper =
        TestingModuleBuilder::WrapCode(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index_2);
    let js_trampoline = Cast_JSFunction_d281(
        Utils::OpenDirectHandle_Function_ptr(
            Local_Function::op_deref(&Local_Function::Cast_Value(CompileRun(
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
    let global = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            Context::global_object(crate::src::execution::isolate::Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let mut maybe_exc = MaybeDirectHandle_Object::new();
    let mut args: [DirectHandle_Object; 1] =
        [DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(js_wasm_wrapper)];
    let returnObjMaybe = Execution::TryCall(
        isolate,
        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(js_trampoline),
        global,
        base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut args)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        execution_message_handling::kReport,
        &raw mut maybe_exc,
    );
    rt::check!(returnObjMaybe.is_null(), V8_Fatal, c"returnObjMaybe.is_null()");
    let expected_exceptions: [ExceptionInfo; 5] = [
        ExceptionInfo { func_name: c"a".as_ptr(), line_nr: 3, column: 8 },
        ExceptionInfo { func_name: c"js".as_ptr(), line_nr: 4, column: 2 },
        ExceptionInfo { func_name: c"$main".as_ptr(), line_nr: 1, column: 8 },
        ExceptionInfo { func_name: c"$call_main".as_ptr(), line_nr: 1, column: 21 },
        ExceptionInfo { func_name: c"callFn".as_ptr(), line_nr: 1, column: 24 },
    ];
    CheckExceptionInfos_5(isolate, maybe_exc.ToHandleChecked(), &raw const expected_exceptions);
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
        RunWasm_CollectDetailedWasmStack_ExplicitThrowFromJs(test_execution_tier::kLiftoff);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_test_info_() {
    *WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d30c);
        string::ctor_0(t_1.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_d30c::release({
                *t_4.p() = make_unique_8323();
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
        RunWasm_CollectDetailedWasmStack_ExplicitThrowFromJs(test_execution_tier::kTurbofan);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_test_info_() {
    *WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad0a);
        string::ctor_0(t_1.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_ad0a::release({
                *t_4.p() = make_unique_de04();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_CollectDetailedWasmStack_WasmUrl(execution_tier: TestExecutionTier) {
    // Create a WasmRunner with stack checks and traps enabled.
    rt::large!(r, WasmRunner_i32);
    WasmRunner_i32::ctor_mutrtcvoid_i8_array_ref(
        r,
        execution_tier,
        &mut std::ptr::null_mut::<rt::c_void>(),
        c"main".as_ptr() as *const [i8; 5],
    );
    let _r = rt::guard(r);
    let mut trap_code = rt::room!(vector_u8);
    vector_u8::ctor_u8_ref(&raw mut trap_code, 1, &(kExprUnreachable as u8));
    let _trap_code = rt::guard(&raw mut trap_code);
    WasmRunnerBase::Build_u8_ptr(
        r as *mut WasmRunnerBase,
        vector_u8::data(&raw mut trap_code),
        vector_u8::data(&raw mut trap_code).add(vector_u8::size(&raw const trap_code)),
    );
    let f: *mut WasmFunctionCompiler = WasmRunnerBase::NewFunction_i32(r as *mut WasmRunnerBase, c"call_main".as_ptr());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        f,
        initializer_list_const_u8 {
            __begin_: &[kExprCallFunction as u8, 0] as *const [u8; 2] as *const u8,
            __size_: 2,
        },
    );
    let wasm_index = WasmFunctionCompiler::function_index(f);
    let js_wasm_wrapper = TestingModuleBuilder::WrapCode(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index);
    let js_trampoline = Cast_JSFunction_d281(
        Utils::OpenDirectHandle_Function_ptr(
            Local_Function::op_deref(&Local_Function::Cast_Value(CompileRun(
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
    let source_url = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        crate::src::execution::isolate::Isolate::factory(isolate),
        string_view::__Cr_new_i8_ptr_1bb49(url),
    ));
    Script::set_source_url(
        WasmModuleObject::script(
            WasmInstanceObject::module_object(
                TestingModuleBuilder::instance_object(WasmRunnerBase::builder(r as *mut WasmRunnerBase))
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
            )
            .op_arrow(),
        )
        .op_arrow(),
        Tagged_Union_String__Undefined::new_String_(source_url.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    // Run the js wrapper.
    let global = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            Context::global_object(crate::src::execution::isolate::Isolate::context(isolate).op_arrow()).base.base,
        ),
        isolate,
    );
    let mut maybe_exc = MaybeDirectHandle_Object::new();
    let mut args: [DirectHandle_Object; 1] =
        [DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(js_wasm_wrapper)];
    let maybe_return_obj = Execution::TryCall(
        isolate,
        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(js_trampoline),
        global,
        base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut args)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        execution_message_handling::kReport,
        &raw mut maybe_exc,
    );
    rt::check!(maybe_return_obj.is_null(), V8_Fatal, c"maybe_return_obj.is_null()");
    let exception: DirectHandle_Object = maybe_exc.ToHandleChecked();
    // Extract stack trace from the exception.
    let stack_trace_object =
        DirectHandle_FixedArray::new_FixedArray(crate::src::execution::isolate::Isolate::GetSimpleStackTrace(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(exception, SourceLocation::CurrentIfDebug()),
        ));
    let _cmp = CmpNEImpl_u32_u32(
        0,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*stack_trace_object.op_arrow().op_arrow().op_arrow()).base.base,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0u != stack_trace_object->length().value()");
    let stack_frame = DirectHandle_CallSiteInfo::new(
        Cast_CallSiteInfo_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                stack_trace_object.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                0,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let maybe_stack_trace_str = SerializeCallSiteInfo(isolate, stack_frame, kThrowOnError);
    rt::check!(!maybe_stack_trace_str.is_null(), V8_Fatal, c"!maybe_stack_trace_str.is_null()");
    let stack_trace_str: DirectHandle_String_ = maybe_stack_trace_str.ToHandleChecked();
    let _cmp: bool = {
        rt::temp!(t_2, unique_ptr_i8_array);
        rt::temp!(t_1, string);
        string::ctor_0(
            t_1.p(),
            (*{
                *t_2.p() =
                    String_::ToCString(stack_trace_str.op_arrow().op_arrow().op_arrow(), std::ptr::null_mut::<usize>());
                t_2.live()
            })
            .get(),
            rt::zeroed!(allocator_i8),
        );
        CmpNEImpl_usize_usize(string::find_i8_ptr_usize_const(t_1.live(), url, 0), usize::MAX)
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
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_CollectDetailedWasmStack_WasmUrl(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test_test_info_() {
    *WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c644);
        string::ctor_0(t_1.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_c644::release({
                *t_4.p() = __Cr_make_unique_39c1_712_d39c1();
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
        RunWasm_CollectDetailedWasmStack_WasmUrl(test_execution_tier::kTurbofan);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test_test_info_() {
    *WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e687);
        string::ctor_0(t_1.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_e687::release({
                *t_4.p() = make_unique_23c9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_CollectDetailedWasmStack_WasmError(execution_tier: TestExecutionTier) {
    for pos_shift in 0..3i32 {
        // Test a position with 1, 2 or 3 bytes needed to represent it.
        let unreachable_pos: i32 = 1i32.wrapping_shl(8i32.wrapping_mul(pos_shift) as u32);
        // Create a WasmRunner with stack checks and traps enabled.
        rt::large!(r, WasmRunner_i32);
        WasmRunner_i32::ctor_mutrtcvoid_i8_array_ref(
            r,
            execution_tier,
            &mut std::ptr::null_mut::<rt::c_void>(),
            c"main".as_ptr() as *const [i8; 5],
        );
        let _r = rt::guard(r);
        let mut trap_code = rt::room!(vector_u8);
        vector_u8::ctor_u8_ref(&raw mut trap_code, unreachable_pos.wrapping_add(1) as usize, &(kExprNop as u8));
        let _trap_code = rt::guard(&raw mut trap_code);
        *vector_u8::op_index(&raw mut trap_code, unreachable_pos as usize) = kExprUnreachable as u8;
        WasmRunnerBase::Build_u8_ptr(
            r as *mut WasmRunnerBase,
            vector_u8::data(&raw mut trap_code),
            vector_u8::data(&raw mut trap_code).add(vector_u8::size(&raw const trap_code)),
        );
        let wasm_index_1 = (*WasmRunnerBase::function(r as *mut WasmRunnerBase)).func_index;
        let f2: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32(r as *mut WasmRunnerBase, c"call_main".as_ptr());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            f2,
            initializer_list_const_u8 {
                __begin_: &[kExprCallFunction as u8, 0] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let wasm_index_2 = WasmFunctionCompiler::function_index(f2);
        let js_wasm_wrapper =
            TestingModuleBuilder::WrapCode(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index_2);
        let js_trampoline = Cast_JSFunction_d281(
            Utils::OpenDirectHandle_Function_ptr(
                Local_Function::op_deref(&Local_Function::Cast_Value(CompileRun(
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
        let global = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::global_object(crate::src::execution::isolate::Isolate::context(isolate).op_arrow()).base.base,
            ),
            isolate,
        );
        let mut maybe_exc = MaybeDirectHandle_Object::new();
        let mut args: [DirectHandle_Object; 1] =
            [DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(js_wasm_wrapper)];
        let maybe_return_obj = Execution::TryCall(
            isolate,
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(js_trampoline),
            global,
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            execution_message_handling::kReport,
            &raw mut maybe_exc,
        );
        rt::check!(maybe_return_obj.is_null(), V8_Fatal, c"maybe_return_obj.is_null()");
        let exception: DirectHandle_Object = maybe_exc.ToHandleChecked();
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
        let expected_main_pos: i32 = unreachable_pos
            .wrapping_add(main_offset)
            .wrapping_add(RunWasm_CollectDetailedWasmStack_WasmError_kMainLocalsLength)
            .wrapping_add(1);
        let expected_call_main_pos: i32 =
            call_main_offset.wrapping_add(RunWasm_CollectDetailedWasmStack_WasmError_kMainLocalsLength).wrapping_add(1);
        let expected_exceptions: [ExceptionInfo; 3] = [
            ExceptionInfo { func_name: c"$main".as_ptr(), line_nr: 1, column: expected_main_pos },
            ExceptionInfo { func_name: c"$call_main".as_ptr(), line_nr: 1, column: expected_call_main_pos },
            ExceptionInfo { func_name: c"callFn".as_ptr(), line_nr: 1, column: 24 },
        ];
        CheckExceptionInfos_3(isolate, exception, &raw const expected_exceptions);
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
        RunWasm_CollectDetailedWasmStack_WasmError(test_execution_tier::kLiftoff);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test_test_info_() {
    *WasmStackTest_RunWasmLiftoff_CollectDetailedWasmStack_WasmError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fff6);
        string::ctor_0(t_1.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_CollectDetailedWasmStack_WasmError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                236,
            ),
            unique_ptr_fff6::release({
                *t_4.p() = make_unique_0e88();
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
        RunWasm_CollectDetailedWasmStack_WasmError(test_execution_tier::kTurbofan);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test_test_info_() {
    *WasmStackTest_RunWasmTurbofan_CollectDetailedWasmStack_WasmError_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cc60_bcc60);
        string::ctor_0(t_1.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_CollectDetailedWasmStack_WasmError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                236,
            ),
            __Cr_unique_ptr_cc60_bcc60::release({
                *t_4.p() = make_unique_9039();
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
