// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-trap-position-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_debug::StackTrace;
use crate::include::v8_local_handle::Local_Function;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::strong_alias::{SafeHeapObjectSize, SharedFlag};
use crate::src::base::vector::base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69;
use crate::src::codegen::machine_type::MachineType;
use crate::src::copies::base::logging::CmpEQImpl_i32_u32;
use crate::src::copies::lib::initializer_list::initializer_list_const_u8;
use crate::src::execution::execution::{Execution, execution_message_handling};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_CallSiteInfo, DirectHandle_JSFunction, DirectHandle_JSReceiver, DirectHandle_Object,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_Object;
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{
    Cast_CallSiteInfo_Object_Tagged, Cast_JSFunction_JSReceiver_Handle, Cast_JSObject_Object_DirectHandle,
    Cast_String__8577,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::IsJSError;
use crate::src::objects::objects::Print;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::wasm::wasm_constants::kVoidCode;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_opcodes::{
    kExprCallFunction, kExprDrop, kExprEnd, kExprI32Const, kExprIf, kExprNop, kExprUnreachable,
};
use crate::test_::common::wasm::wasm_macro_gen::LoadStoreOpcodeOf;
use crate::test_::common::wasm::wasm_run_utils::{
    TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_b7d6_712_6b7d6, make_unique_092d, make_unique_eb76, make_unique_f585, unique_ptr_0aca,
    unique_ptr_de00, unique_ptr_e2d2, unique_ptr_f228,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, SuiteApiResolver_WasmExecutionTestBase,
};
use crate::test_::unittests::wasm::wasm_runner::{CompileRun, WasmExecutionTestBase, WasmRunner_void};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionInfo {
    pub func_name: *const i8,
    pub line_nr: i32,
    pub column: i32,
}

pub unsafe fn CheckExceptionInfos_2(
    isolate: *mut Isolate,
    exc: DirectHandle_Object,
    excInfos: *const [ExceptionInfo; 2],
) {
    rt::check!(IsJSError(exc.op_deref()), V8_Fatal, c"IsJSError(*exc)");
    Print(exc.op_deref());
    // Extract stack frame from the exception.
    let stack = Isolate::GetSimpleStackTrace(
        isolate,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(Cast_JSObject_Object_DirectHandle(
            exc,
            SourceLocation::CurrentIfDebug(),
        )),
    );
    let _cmp = CmpEQImpl_i32_u32(
        2,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*stack.op_arrow().op_arrow()).base.base,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"N == stack->length().value()");
    for i in 0..2i32 {
        let info = DirectHandle_CallSiteInfo::new(
            Cast_CallSiteInfo_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    stack.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut func_name = String_::ToCString(
            Cast_String__8577(CallSiteInfo::GetFunctionName(info), SourceLocation::CurrentIfDebug())
                .op_arrow()
                .op_arrow()
                .op_arrow(),
            std::ptr::null_mut::<usize>(),
        );
        let _func_name = rt::guard(&raw mut func_name);
        let exp_ = (*(excInfos as *const ExceptionInfo).offset(i as isize)).func_name;
        let found_ = func_name.get() as *const i8;
        if found_.is_null() || strcmp(exp_, found_) != 0 {
            V8_Fatal(
                c"Check failed: (%s) != (%s) ('%s' vs '%s').".as_ptr(),
                rt::va!(
                    c"excInfos[i].func_name".as_ptr(),
                    c"func_name.get()".as_ptr(),
                    exp_,
                    if !found_.is_null() { found_ } else { c"<null>".as_ptr() }
                ),
            );
        }
        let _cmp = CmpEQImpl_i32_i32(
            (*(excInfos as *const ExceptionInfo).offset(i as isize)).line_nr,
            CallSiteInfo::GetLineNumber(info),
        );
        rt::check!(_cmp, V8_Fatal, c"excInfos[i].line_nr == CallSiteInfo::GetLineNumber(info)");
        let _cmp = CmpEQImpl_i32_i32(
            (*(excInfos as *const ExceptionInfo).offset(i as isize)).column,
            CallSiteInfo::GetColumnNumber(info),
        );
        rt::check!(_cmp, V8_Fatal, c"excInfos[i].column == CallSiteInfo::GetColumnNumber(info)");
    }
}

pub unsafe fn CheckExceptionInfos_3(
    isolate: *mut Isolate,
    exc: DirectHandle_Object,
    excInfos: *const [ExceptionInfo; 3],
) {
    rt::check!(IsJSError(exc.op_deref()), V8_Fatal, c"IsJSError(*exc)");
    Print(exc.op_deref());
    // Extract stack frame from the exception.
    let stack = Isolate::GetSimpleStackTrace(
        isolate,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(Cast_JSObject_Object_DirectHandle(
            exc,
            SourceLocation::CurrentIfDebug(),
        )),
    );
    let _cmp = CmpEQImpl_i32_u32(
        3,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*stack.op_arrow().op_arrow()).base.base,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"N == stack->length().value()");
    for i in 0..3i32 {
        let info = DirectHandle_CallSiteInfo::new(
            Cast_CallSiteInfo_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    stack.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut func_name = String_::ToCString(
            Cast_String__8577(CallSiteInfo::GetFunctionName(info), SourceLocation::CurrentIfDebug())
                .op_arrow()
                .op_arrow()
                .op_arrow(),
            std::ptr::null_mut::<usize>(),
        );
        let _func_name = rt::guard(&raw mut func_name);
        let exp_ = (*(excInfos as *const ExceptionInfo).offset(i as isize)).func_name;
        let found_ = func_name.get() as *const i8;
        if found_.is_null() || strcmp(exp_, found_) != 0 {
            V8_Fatal(
                c"Check failed: (%s) != (%s) ('%s' vs '%s').".as_ptr(),
                rt::va!(
                    c"excInfos[i].func_name".as_ptr(),
                    c"func_name.get()".as_ptr(),
                    exp_,
                    if !found_.is_null() { found_ } else { c"<null>".as_ptr() }
                ),
            );
        }
        let _cmp = CmpEQImpl_i32_i32(
            (*(excInfos as *const ExceptionInfo).offset(i as isize)).line_nr,
            CallSiteInfo::GetLineNumber(info),
        );
        rt::check!(_cmp, V8_Fatal, c"excInfos[i].line_nr == CallSiteInfo::GetLineNumber(info)");
        let _cmp = CmpEQImpl_i32_i32(
            (*(excInfos as *const ExceptionInfo).offset(i as isize)).column,
            CallSiteInfo::GetColumnNumber(info),
        );
        rt::check!(_cmp, V8_Fatal, c"excInfos[i].column == CallSiteInfo::GetColumnNumber(info)");
    }
}

pub unsafe fn RunWasm_Unreachable(execution_tier: TestExecutionTier) {
    // Create a WasmRunner with stack checks and traps enabled.
    rt::large!(r, WasmRunner_void);
    WasmRunner_void::ctor_mutrtcvoid_i8_array_ref(
        r,
        execution_tier,
        &mut std::ptr::null_mut::<rt::c_void>(),
        c"main".as_ptr() as *const [i8; 5],
    );
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 { __begin_: &[kExprUnreachable as u8] as *const [u8; 1] as *const u8, __size_: 1 },
    );
    let wasm_index = (*WasmRunnerBase::function(r as *mut WasmRunnerBase)).func_index;
    let js_wasm_wrapper = TestingModuleBuilder::WrapCode(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index);
    let js_trampoline = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_JSReceiver_Handle(
        Utils::OpenHandle_Function_ptr(
            Local_Function::op_deref(&Local_Function::Cast_Value(CompileRun(
                c"(function callFn(fn) { fn(); })".as_ptr(),
            ))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    let isolate = WasmExecutionTestBase::current_i_isolate();
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kOverview);
    let global = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Context::global_object(Isolate::context(isolate).op_arrow()).base.base),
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
    let expected_exceptions: [ExceptionInfo; 2] = [
        ExceptionInfo { func_name: c"main".as_ptr(), line_nr: 1, column: 7 },
        ExceptionInfo { func_name: c"callFn".as_ptr(), line_nr: 1, column: 24 },
    ];
    CheckExceptionInfos_2(isolate, maybe_exc.ToHandleChecked(), &raw const expected_exceptions);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test_vtable {
    pub destroy: unsafe fn(*mut WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test),
    pub delete: unsafe fn(*mut WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test),
    pub SetUp: unsafe fn(*mut WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test),
    pub TearDown: unsafe fn(*mut WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test),
    pub TestBody: unsafe fn(*mut WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test),
    pub Setup:
        unsafe fn(*mut WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test_VTABLE: rt::Const<(
    rt::VTable<WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test_vtable {
        destroy: WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test::dtor,
        delete: |p0| unsafe {
            WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Unreachable(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test_test_info_() {
    *WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e2d2);
        string::ctor_0(t_1.p(), c"WasmTrapPositionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Unreachable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                72,
            ),
            unique_ptr_e2d2::release({
                *t_4.p() = make_unique_092d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTrapPositionTest_RunWasmLiftoff_Unreachable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test_vtable {
    pub destroy: unsafe fn(*mut WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test),
    pub delete: unsafe fn(*mut WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test),
    pub SetUp: unsafe fn(*mut WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test),
    pub TearDown: unsafe fn(*mut WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test),
    pub TestBody: unsafe fn(*mut WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test),
    pub Setup: unsafe fn(
        *mut WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test_VTABLE: rt::Const<(
    rt::VTable<WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test_vtable {
        destroy: WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test::dtor,
        delete: |p0| unsafe {
            WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Unreachable(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test_test_info_() {
    *WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de00);
        string::ctor_0(t_1.p(), c"WasmTrapPositionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Unreachable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                72,
            ),
            unique_ptr_de00::release({
                *t_4.p() = __Cr_make_unique_b7d6_712_6b7d6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTrapPositionTest_RunWasmTurbofan_Unreachable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_IllegalLoad(execution_tier: TestExecutionTier) {
    rt::large!(r, WasmRunner_void);
    WasmRunner_void::ctor_mutrtcvoid_i8_array_ref(
        r,
        execution_tier,
        &mut std::ptr::null_mut::<rt::c_void>(),
        c"main".as_ptr() as *const [i8; 5],
    );
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        0,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                kExprIf as u8,
                kVoidCode,
                kExprI32Const as u8,
                (-3i32 & ((1 << 7) - 1)) as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                0,
                0,
                kExprDrop as u8,
                kExprEnd as u8,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let wasm_index_1 = (*WasmRunnerBase::function(r as *mut WasmRunnerBase)).func_index;
    let f2: *mut WasmFunctionCompiler =
        WasmRunnerBase::NewFunction_void(r as *mut WasmRunnerBase, c"call_main".as_ptr());
    // Insert a NOP such that the position of the call is not one.
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        f2,
        initializer_list_const_u8 {
            __begin_: &[kExprNop as u8, kExprCallFunction as u8, wasm_index_1 as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let wasm_index_2 = WasmFunctionCompiler::function_index(f2);
    let js_wasm_wrapper =
        TestingModuleBuilder::WrapCode(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index_2);
    let js_trampoline = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_JSReceiver_Handle(
        Utils::OpenHandle_Function_ptr(
            Local_Function::op_deref(&Local_Function::Cast_Value(CompileRun(
                c"(function callFn(fn) { fn(); })".as_ptr(),
            ))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    ));
    let isolate = WasmExecutionTestBase::current_i_isolate();
    Isolate::SetCaptureStackTraceForUncaughtExceptions(isolate, true, 10, StackTrace::kOverview);
    let global = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Context::global_object(Isolate::context(isolate).op_arrow()).base.base),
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
    let expected_exceptions: [ExceptionInfo; 3] = [
        ExceptionInfo { func_name: c"main".as_ptr(), line_nr: 1, column: 13 },
        ExceptionInfo { func_name: c"call_main".as_ptr(), line_nr: 1, column: 30 },
        ExceptionInfo { func_name: c"callFn".as_ptr(), line_nr: 1, column: 24 },
    ];
    CheckExceptionInfos_3(isolate, maybe_exc.ToHandleChecked(), &raw const expected_exceptions);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test_vtable {
    pub destroy: unsafe fn(*mut WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test),
    pub delete: unsafe fn(*mut WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test),
    pub SetUp: unsafe fn(*mut WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test),
    pub TearDown: unsafe fn(*mut WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test),
    pub TestBody: unsafe fn(*mut WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test),
    pub Setup:
        unsafe fn(*mut WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test_VTABLE: rt::Const<(
    rt::VTable<WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test_vtable {
        destroy: WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test::dtor,
        delete: |p0| unsafe {
            WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_IllegalLoad(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test_test_info_() {
    *WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0aca);
        string::ctor_0(t_1.p(), c"WasmTrapPositionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_IllegalLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                105,
            ),
            unique_ptr_0aca::release({
                *t_4.p() = make_unique_eb76();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTrapPositionTest_RunWasmLiftoff_IllegalLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test_vtable {
    pub destroy: unsafe fn(*mut WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test),
    pub delete: unsafe fn(*mut WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test),
    pub SetUp: unsafe fn(*mut WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test),
    pub TearDown: unsafe fn(*mut WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test),
    pub TestBody: unsafe fn(*mut WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test),
    pub Setup: unsafe fn(
        *mut WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test_VTABLE: rt::Const<(
    rt::VTable<WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test_vtable {
        destroy: WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test::dtor,
        delete: |p0| unsafe {
            WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_IllegalLoad(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test_test_info_() {
    *WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f228);
        string::ctor_0(t_1.p(), c"WasmTrapPositionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_IllegalLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                105,
            ),
            unique_ptr_f228::release({
                *t_4.p() = make_unique_f585();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTrapPositionTest_RunWasmTurbofan_IllegalLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
