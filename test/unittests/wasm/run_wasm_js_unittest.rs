// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-js-unittest.cc

use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0431_c0431, __Cr_unique_ptr_1696_71696, __Cr_unique_ptr_40cc_540cc, __Cr_unique_ptr_4ea3_44ea3,
    __Cr_unique_ptr_657e_e657e, __Cr_unique_ptr_a042_4a042, __Cr_unique_ptr_a88e_6a88e, __Cr_unique_ptr_a9b4_ca9b4,
    __Cr_unique_ptr_aacf_4aacf, __Cr_unique_ptr_c2ff_ac2ff, __Cr_unique_ptr_cf9d_3cf9d, __Cr_unique_ptr_d74a_ed74a,
    __Cr_unique_ptr_e36a_ce36a, __Cr_unique_ptr_f03d_3f03d, make_unique_T_712, unique_ptr_013c, unique_ptr_0345,
    unique_ptr_06e5, unique_ptr_09a6, unique_ptr_0dfa, unique_ptr_0f56, unique_ptr_139b, unique_ptr_1606,
    unique_ptr_1d3c, unique_ptr_1e66, unique_ptr_2134, unique_ptr_2f35, unique_ptr_3552, unique_ptr_3ae5,
    unique_ptr_444a, unique_ptr_47cc, unique_ptr_4b1a, unique_ptr_4ca8, unique_ptr_565b, unique_ptr_61c1,
    unique_ptr_6205, unique_ptr_6385, unique_ptr_63e4, unique_ptr_722d, unique_ptr_730c, unique_ptr_7389,
    unique_ptr_75de, unique_ptr_7651, unique_ptr_76dd, unique_ptr_78c6, unique_ptr_7b08, unique_ptr_7bb7,
    unique_ptr_801e, unique_ptr_8958, unique_ptr_8c9f, unique_ptr_903e, unique_ptr_9a5b, unique_ptr_9aa9,
    unique_ptr_9d63, unique_ptr_9e28, unique_ptr_a23b, unique_ptr_a449, unique_ptr_a872, unique_ptr_b5d6,
    unique_ptr_b696, unique_ptr_b9d0, unique_ptr_c036, unique_ptr_c572, unique_ptr_c653, unique_ptr_ca64,
    unique_ptr_cc3a, unique_ptr_d5a5, unique_ptr_d982, unique_ptr_dc7a, unique_ptr_dc7e, unique_ptr_e18e,
    unique_ptr_e1eb, unique_ptr_e441, unique_ptr_e770, unique_ptr_e96b, unique_ptr_ebf0, unique_ptr_eca5,
    unique_ptr_eda5, unique_ptr_f586, unique_ptr_fd07, unique_ptr_fe9b,
};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpLEImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::strings::SNPrintF;
use crate::src::base::vector::{base_VectorOf_T_256_260ef, base_VectorOf_T_usize_249_a1b3f, base_Vector_d161b};
use crate::src::codegen::signature::Signature;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::wasm::value_type::{ValueType, kWasmF64, kWasmFuncRef};
use crate::src::wasm::wasm_opcodes::{
    kExprCallFunction, kExprF32Div, kExprF64Add, kExprF64Const, kExprI32Const, kExprI32Popcnt, kExprI32Sub,
    kExprLocalGet, kExprReturnCall, kExprReturnCallIndirect,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::ToByte_ModuleTypeIndex;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_f32_f32_f32, CommonWasmRunner_f64_f64_f64, CommonWasmRunner_i32_i32_i32,
    ManuallyImportedJSFunction, TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase,
    test_execution_tier, wasm_CommonWasmRunner_ed68f,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::{
    CompileRun, WasmExecutionTestBase, WasmRunner_f32_f32_f32, WasmRunner_f64_f64_f64, WasmRunner_i32_i32_i32,
    wasm_WasmRunner_2f23b, wasm_WasmRunner_97b6d,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

/// A helper for generating predictable but unique argument values that
/// are easy to debug (e.g. with misaligned stacks).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredictableInputValues {
    pub base_: i32,
}

impl PredictableInputValues {
    #[inline]
    pub unsafe fn new(base: i32) -> Self { Self { base_: base } }

    #[inline]
    pub unsafe fn arg_d(this: *mut Self, which: i32) -> f64 {
        (*this).base_.wrapping_mul(which) as f64 + (which & 1) as f64 * 0.5
    }
}

pub unsafe fn CreateJSSelector(sig: *mut Signature<ValueType>, which: i32) -> ManuallyImportedJSFunction {
    let kMaxParams: i32 = 11;
    let _cmp = CmpLTImpl_i32_i32(which, Signature::<ValueType>::parameter_count(sig) as i32);
    rt::check!(_cmp, V8_Fatal, c"which < static_cast<int>(sig->parameter_count())");
    let _cmp = CmpLTImpl_i32_i32(Signature::<ValueType>::parameter_count(sig) as i32, kMaxParams);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int>(sig->parameter_count()) < kMaxParams");
    rt::local!(source, __Cr_array_b7f31<i8, 256>);
    let param = (b'a' as i32).wrapping_add(which) as i8;
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(source),
        c"(function(%s) { return %c; })".as_ptr(),
        rt::va!(
            *(CreateJSSelector_formals.p() as *mut *const i8).add(Signature::<ValueType>::parameter_count(sig)),
            param as i32
        ),
    );
    let js_function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
        Utils::OpenDirectHandle_Function_ptr(
            Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(
                __Cr_array_b7f31::<i8, 256>::data(source),
            ))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let import = ManuallyImportedJSFunction { sig: sig, js_function };
    import
}

pub static CreateJSSelector_formals: rt::Global<[*const i8; 11]> = rt::Global::new([
    rt::EMPTY.as_ptr(),
    c"a".as_ptr(),
    c"a,b".as_ptr(),
    c"a,b,c".as_ptr(),
    c"a,b,c,d".as_ptr(),
    c"a,b,c,d,e".as_ptr(),
    c"a,b,c,d,e,f".as_ptr(),
    c"a,b,c,d,e,f,g".as_ptr(),
    c"a,b,c,d,e,f,g,h".as_ptr(),
    c"a,b,c,d,e,f,g,h,i".as_ptr(),
    c"a,b,c,d,e,f,g,h,i,j".as_ptr(),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_Int32Sub_jswrapped(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_63e4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_Int32Sub_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                73,
            ),
            unique_ptr_63e4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test>::internal_new_ac8b0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_Int32Sub_jswrapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_Int32Sub_jswrapped(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d3c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_Int32Sub_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                73,
            ),
            unique_ptr_1d3c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test>,
                >(TestFactoryImpl::<
                    RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test,
                >::internal_new_e9f5c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_Int32Sub_jswrapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_Int32Sub_jswrapped(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_i32_i32_i32);
    WasmRunner_i32_i32_i32::wasm_ctor_TestExecutionTier_91_dde95(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI32Sub as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    CommonWasmRunner_i32_i32_i32::CheckCallViaJS_i32(r as *mut CommonWasmRunner_i32_i32_i32, 33.0, 44, 11);
    CommonWasmRunner_i32_i32_i32::CheckCallViaJS_i32(
        r as *mut CommonWasmRunner_i32_i32_i32,
        -8723487.0,
        -8000000,
        723487,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_Float32Div_jswrapped(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e28);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_Float32Div_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_9e28::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test>,
                >(TestFactoryImpl::<
                    RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test,
                >::internal_new_9ba0c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_Float32Div_jswrapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_Float32Div_jswrapped(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_444a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_Float32Div_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_444a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test>,
                >(TestFactoryImpl::<
                    RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test,
                >::internal_new_87858());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_Float32Div_jswrapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_Float32Div_jswrapped(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_f32_f32_f32);
    WasmRunner_f32_f32_f32::wasm_ctor_TestExecutionTier_91_5f515(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprF32Div as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    CommonWasmRunner_f32_f32_f32::CheckCallViaJS(r as *mut CommonWasmRunner_f32_f32_f32, 92.0, 46.0, 0.5f64 as f32);
    CommonWasmRunner_f32_f32_f32::CheckCallViaJS(r as *mut CommonWasmRunner_f32_f32_f32, 64.0, -16.0, -0.25f64 as f32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_Float64Add_jswrapped(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c2ff_ac2ff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_Float64Add_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                89,
            ),
            __Cr_unique_ptr_c2ff_ac2ff::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test>,
                >(TestFactoryImpl::<
                    RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test,
                >::internal_new_ef093());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_Float64Add_jswrapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_Float64Add_jswrapped(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7389);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_Float64Add_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_7389::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test>,
                >(TestFactoryImpl::<
                    RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test,
                >::internal_new_c3f0d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_Float64Add_jswrapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_Float64Add_jswrapped(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_f64_f64_f64);
    WasmRunner_f64_f64_f64::wasm_ctor_TestExecutionTier_91_d5d66(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprF64Add as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    CommonWasmRunner_f64_f64_f64::CheckCallViaJS_f64(r as *mut CommonWasmRunner_f64_f64_f64, 3.0, 2.0, 1.0);
    CommonWasmRunner_f64_f64_f64::CheckCallViaJS_f64(r as *mut CommonWasmRunner_f64_f64_f64, -5.5, -5.25, -0.25);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_I32Popcount_jswrapped(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ae5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_I32Popcount_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_3ae5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test>,
                >(TestFactoryImpl::<
                    RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test,
                >::internal_new_e07d4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_I32Popcount_jswrapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_I32Popcount_jswrapped(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f35);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_I32Popcount_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_2f35::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test>,
                >(TestFactoryImpl::<
                    RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test,
                >::internal_new_2bff0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_I32Popcount_jswrapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_I32Popcount_jswrapped(execution_tier: TestExecutionTier) {
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprI32Popcnt as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    wasm_CommonWasmRunner_ed68f::<i32, i32>::CheckCallViaJS(r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>, 2.0, 9);
    wasm_CommonWasmRunner_ed68f::<i32, i32>::CheckCallViaJS(r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>, 3.0, 11);
    wasm_CommonWasmRunner_ed68f::<i32, i32>::CheckCallViaJS(r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>, 6.0, 0x3F);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_CallJS_Add_jswrapped(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_09a6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_CallJS_Add_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_09a6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test>,
                >(TestFactoryImpl::<
                    RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test,
                >::internal_new_c1011());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_CallJS_Add_jswrapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_CallJS_Add_jswrapped(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8958);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_CallJS_Add_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_8958::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test>,
                >(TestFactoryImpl::<
                    RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test,
                >::internal_new_52a09());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_CallJS_Add_jswrapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_CallJS_Add_jswrapped(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::InitIsolateOnce()));
    let source: *const i8 = c"(function(a) { return a + 99; })".as_ptr();
    let js_function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
        Utils::OpenDirectHandle_Function_ptr(
            Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(source))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::i_i(), js_function };
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_ManuallyImportedJSFunction_ptr_TestExecutionTier_ManuallyImportedJSFunction_pt_56ca0(r, execution_tier, &mut &raw mut import);
    let _r = rt::guard(r);
    let js_index: u32 = 0;
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprCallFunction as u8, js_index as u8] as *const [u8; 4] as *const u8,
            __size_: 4,
        },
    );
    wasm_CommonWasmRunner_ed68f::<i32, i32>::CheckCallViaJS(r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>, 101.0, 2);
    wasm_CommonWasmRunner_ed68f::<i32, i32>::CheckCallViaJS(
        r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
        199.0,
        100,
    );
    wasm_CommonWasmRunner_ed68f::<i32, i32>::CheckCallViaJS(
        r as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
        -666666801.0,
        -666666900,
    );
}

pub unsafe fn RunJSSelectTest(tier: TestExecutionTier, which: i32) {
    let kMaxParams: i32 = 8;
    let mut inputs = PredictableInputValues::new(0x100);
    let type_ = kWasmF64.to_ValueType();
    let mut types: [ValueType; 9] = [type_, type_, type_, type_, type_, type_, type_, type_, type_];
    for num_params in which.wrapping_add(1)..kMaxParams {
        let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::InitIsolateOnce()));
        let mut sig = Signature::<ValueType>::new(1, num_params as usize, &raw mut types as *const ValueType);
        let mut import = CreateJSSelector(&raw mut sig, which);
        rt::local!(r, wasm_WasmRunner_2f23b<()>);
        wasm_WasmRunner_2f23b::<()>::ctor_ManuallyImportedJSFunction_ptr(r, tier, &mut &raw mut import);
        let _r = rt::guard(r);
        let js_index: u32 = 0;
        let t = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        {
            let mut code = vector_JsType::new();
            let _code = rt::guard(&raw mut code);
            for i in 0..num_params {
                let mut buf: [u8; 9] = [
                    kExprF64Const as u8,
                    base_bit_cast_T_144_2b5b3::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) as u8,
                    (base_bit_cast_T_144_2b5b3::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 8)
                        as u8,
                    (base_bit_cast_T_144_2b5b3::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 16)
                        as u8,
                    (base_bit_cast_T_144_2b5b3::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 24)
                        as u8,
                    (base_bit_cast_T_144_2b5b3::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 32)
                        as u8,
                    (base_bit_cast_T_144_2b5b3::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 40)
                        as u8,
                    (base_bit_cast_T_144_2b5b3::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 48)
                        as u8,
                    (base_bit_cast_T_144_2b5b3::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 56)
                        as u8,
                ];
                for __i in 0..size_of::<[u8; 9]>() {
                    vector_JsType::__Cr_push_back_T_6a5d9(&raw mut code, *(&raw mut buf as *mut u8).add(__i));
                }
            }
            {
                let mut buf_2: [u8; 2] = [kExprCallFunction as u8, js_index as u8];
                for __i in 0..size_of::<[u8; 2]>() {
                    vector_JsType::__Cr_push_back_T_6a5d9(&raw mut code, *(&raw mut buf_2 as *mut u8).add(__i));
                }
            }
            let end = vector_JsType::size(&raw const code);
            vector_JsType::__Cr_push_back_T_65ae3(&raw mut code, 0);
            WasmFunctionCompiler::Build(
                t,
                base_VectorOf_T_usize_249_a1b3f::<u8>(vector_JsType::data(&raw mut code), end).to_Vector_const_u8_u8(),
            );
        }
        let expected = PredictableInputValues::arg_d(&raw mut inputs, which);
        WasmRunnerBase::CheckCallApplyViaJS(
            r as *mut WasmRunnerBase,
            expected,
            WasmFunctionCompiler::function_index(t),
            base_Vector_d161b::<DirectHandle<Object>>::new(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_0(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_722d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_722d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test>::internal_new_e2e65(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_0(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_730c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_730c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test>::internal_new_09ba1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelect_0(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectTest(execution_tier, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_1(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7651);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_7651::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test>::internal_new_dd5f4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_1(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe9b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_fe9b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test>::internal_new_2ddd2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelect_1(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectTest(execution_tier, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_2(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a042_4a042);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                168,
            ),
            __Cr_unique_ptr_a042_4a042::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test>::internal_new_31b73(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_2(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4ea3_44ea3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                168,
            ),
            __Cr_unique_ptr_4ea3_44ea3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test>::internal_new_c4057(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelect_2(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectTest(execution_tier, 2);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_3(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd07);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    173,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                173,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                173,
            ),
            unique_ptr_fd07::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test>::internal_new_606a2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_3(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b5d6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    173,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                173,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                173,
            ),
            unique_ptr_b5d6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test>::internal_new_0b97c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelect_3(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectTest(execution_tier, 3);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_4(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_40cc_540cc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                178,
            ),
            __Cr_unique_ptr_40cc_540cc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test>::internal_new_3ba59(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_4(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9aa9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_9aa9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test>::internal_new_db974(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelect_4(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectTest(execution_tier, 4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_5(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e96b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                183,
            ),
            unique_ptr_e96b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test>::internal_new_7bf7f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_5(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c572);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                183,
            ),
            unique_ptr_c572::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test>::internal_new_4a5bc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelect_5(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectTest(execution_tier, 5);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_6(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d5a5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                188,
            ),
            unique_ptr_d5a5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test>::internal_new_581bd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_6(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc3a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                188,
            ),
            unique_ptr_cc3a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test>::internal_new_ecf3f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelect_6(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectTest(execution_tier, 6);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_7(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cf9d_3cf9d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                193,
            ),
            __Cr_unique_ptr_cf9d_3cf9d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test>::internal_new_df592(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelect_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelect_7(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_565b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                193,
            ),
            unique_ptr_565b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test>::internal_new_9de65(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelect_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelect_7(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectTest(execution_tier, 7);
}

pub unsafe fn RunWASMSelectTest(tier: TestExecutionTier, which: i32) {
    let mut inputs = PredictableInputValues::new(0x200);
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    let kMaxParams: i32 = 8;
    for num_params in which.wrapping_add(1)..kMaxParams {
        let type_ = kWasmF64.to_ValueType();
        let mut types: [ValueType; 9] = [type_, type_, type_, type_, type_, type_, type_, type_, type_];
        let sig = Signature::<ValueType>::new(1, num_params as usize, &raw mut types as *const ValueType);
        rt::local!(r, wasm_WasmRunner_2f23b<()>);
        wasm_WasmRunner_2f23b::<()>::wasm_ctor_TestExecutionTier_91_e370e(r, tier);
        let _r = rt::guard(r);
        let t = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            t,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, which as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let mut args: [DirectHandle<Object>; 8] = [
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 0),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 1),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 2),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 3),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 4),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 5),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 6),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 7),
            )),
        ];
        let expected = PredictableInputValues::arg_d(&raw mut inputs, which);
        WasmRunnerBase::CheckCallApplyViaJS(
            r as *mut WasmRunnerBase,
            expected,
            WasmFunctionCompiler::function_index(t),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut args as *const DirectHandle<Object>,
                kMaxParams as usize,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_0(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f56);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    228,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                228,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                228,
            ),
            unique_ptr_0f56::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test>::internal_new_8aea8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_0(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0345);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    228,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                228,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                228,
            ),
            unique_ptr_0345::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test>::internal_new_6ca9b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelect_0(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectTest(execution_tier, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_1(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_06e5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    233,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                233,
            ),
            unique_ptr_06e5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test>::internal_new_127c7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_1(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc7a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    233,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                233,
            ),
            unique_ptr_dc7a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test>::internal_new_a7390(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelect_1(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectTest(execution_tier, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_2(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a9b4_ca9b4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    238,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                238,
            ),
            __Cr_unique_ptr_a9b4_ca9b4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test>::internal_new_9cb91(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_2(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e1eb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    238,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                238,
            ),
            unique_ptr_e1eb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test>::internal_new_e0268(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelect_2(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectTest(execution_tier, 2);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_3(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_75de);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_75de::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test>::internal_new_86aa0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_3(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1696_71696);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                243,
            ),
            __Cr_unique_ptr_1696_71696::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test>::internal_new_d3f2a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelect_3(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectTest(execution_tier, 3);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_4(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eda5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                248,
            ),
            unique_ptr_eda5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test>::internal_new_c4b76(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_4(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d74a_ed74a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                248,
            ),
            __Cr_unique_ptr_d74a_ed74a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test>::internal_new_93844(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelect_4(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectTest(execution_tier, 4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_5(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3552);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                253,
            ),
            unique_ptr_3552::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test>::internal_new_f88cd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_5(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0431_c0431);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                253,
            ),
            __Cr_unique_ptr_0431_c0431::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test>::internal_new_af56f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelect_5(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectTest(execution_tier, 5);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_6(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a872);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                258,
            ),
            unique_ptr_a872::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test>::internal_new_6d159(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_6(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_47cc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                258,
            ),
            unique_ptr_47cc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test>::internal_new_a56f6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelect_6(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectTest(execution_tier, 6);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_7(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f03d_3f03d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    263,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                263,
            ),
            __Cr_unique_ptr_f03d_3f03d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test>::internal_new_7ae5d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelect_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test),
    pub Setup:
        unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelect_7(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e18e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    263,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                263,
            ),
            unique_ptr_e18e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test>::internal_new_811c4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelect_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelect_7(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectTest(execution_tier, 7);
}

pub unsafe fn RunWASMSelectAlignTest(tier: TestExecutionTier, num_args: i32, num_params: i32) {
    let mut inputs = PredictableInputValues::new(0x300);
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    let type_ = kWasmF64.to_ValueType();
    let mut types: [ValueType; 11] = [type_, type_, type_, type_, type_, type_, type_, type_, type_, type_, type_];
    let sig = Signature::<ValueType>::new(1, num_params as usize, &raw mut types as *const ValueType);
    for which in 0..num_params {
        rt::local!(r, wasm_WasmRunner_2f23b<()>);
        wasm_WasmRunner_2f23b::<()>::wasm_ctor_TestExecutionTier_91_e370e(r, tier);
        let _r = rt::guard(r);
        let t = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            t,
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, which as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let mut args: [DirectHandle<Object>; 10] = [
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 0),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 1),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 2),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 3),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 4),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 5),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 6),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 7),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 8),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 9),
            )),
        ];
        let nan: f64 = f64::NAN;
        let expected: f64 = if which < num_args { PredictableInputValues::arg_d(&raw mut inputs, which) } else { nan };
        WasmRunnerBase::CheckCallApplyViaJS(
            r as *mut WasmRunnerBase,
            expected,
            WasmFunctionCompiler::function_index(t),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut args as *const DirectHandle<Object>,
                num_args as usize,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_0(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f586);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                303,
            ),
            unique_ptr_f586::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test>::internal_new_2ce1c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_0(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2134);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                303,
            ),
            unique_ptr_2134::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test>::internal_new_a6916(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelectAlign_0(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectAlignTest(execution_tier, 0, 1);
    RunWASMSelectAlignTest(execution_tier, 0, 2);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_1(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9d63);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                309,
            ),
            unique_ptr_9d63::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test>::internal_new_66a85(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_1(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7bb7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                309,
            ),
            unique_ptr_7bb7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test>::internal_new_33ba6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelectAlign_1(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectAlignTest(execution_tier, 1, 2);
    RunWASMSelectAlignTest(execution_tier, 1, 3);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_2(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_139b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    315,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                315,
            ),
            unique_ptr_139b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test>::internal_new_620e4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_2(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_61c1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    315,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                315,
            ),
            unique_ptr_61c1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test>::internal_new_d2023(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelectAlign_2(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectAlignTest(execution_tier, 2, 3);
    RunWASMSelectAlignTest(execution_tier, 2, 4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_3(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ebf0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    321,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                321,
            ),
            unique_ptr_ebf0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test>::internal_new_5f373(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_3(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_aacf_4aacf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    321,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                321,
            ),
            __Cr_unique_ptr_aacf_4aacf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test>::internal_new_d0707(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelectAlign_3(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectAlignTest(execution_tier, 3, 3);
    RunWASMSelectAlignTest(execution_tier, 3, 4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_4(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_657e_e657e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    327,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                327,
            ),
            __Cr_unique_ptr_657e_e657e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test>::internal_new_35432(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_4(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b696);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    327,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                327,
            ),
            unique_ptr_b696::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test>::internal_new_7ec39(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelectAlign_4(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectAlignTest(execution_tier, 4, 3);
    RunWASMSelectAlignTest(execution_tier, 4, 4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_7(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eca5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                333,
            ),
            unique_ptr_eca5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test>::internal_new_777b4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_7(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a23b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                333,
            ),
            unique_ptr_a23b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test>::internal_new_da5b3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelectAlign_7(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectAlignTest(execution_tier, 7, 5);
    RunWASMSelectAlignTest(execution_tier, 7, 6);
    RunWASMSelectAlignTest(execution_tier, 7, 7);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_8(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b9d0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                340,
            ),
            unique_ptr_b9d0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test>::internal_new_ae1c6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_8(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e36a_ce36a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                340,
            ),
            __Cr_unique_ptr_e36a_ce36a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test>::internal_new_614d5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelectAlign_8(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectAlignTest(execution_tier, 8, 5);
    RunWASMSelectAlignTest(execution_tier, 8, 6);
    RunWASMSelectAlignTest(execution_tier, 8, 7);
    RunWASMSelectAlignTest(execution_tier, 8, 8);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_9(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8c9f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_8c9f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test>::internal_new_eab7b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_9(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76dd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_76dd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test>::internal_new_8458f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelectAlign_9(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectAlignTest(execution_tier, 9, 6);
    RunWASMSelectAlignTest(execution_tier, 9, 7);
    RunWASMSelectAlignTest(execution_tier, 9, 8);
    RunWASMSelectAlignTest(execution_tier, 9, 9);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_10(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6385);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                356,
            ),
            unique_ptr_6385::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test>::internal_new_95683(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_WASMSelectAlign_10_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_WASMSelectAlign_10(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_013c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                356,
            ),
            unique_ptr_013c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test>,
                >(TestFactoryImpl::<
                    RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test,
                >::internal_new_e5d23());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_WASMSelectAlign_10_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_WASMSelectAlign_10(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunWASMSelectAlignTest(execution_tier, 10, 7);
    RunWASMSelectAlignTest(execution_tier, 10, 8);
    RunWASMSelectAlignTest(execution_tier, 10, 9);
    RunWASMSelectAlignTest(execution_tier, 10, 10);
}

pub unsafe fn RunJSSelectAlignTest(tier: TestExecutionTier, num_args: i32, num_params: i32) {
    let mut inputs = PredictableInputValues::new(0x400);
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    let factory = Isolate::factory(isolate);
    let kMaxParams: i32 = 10;
    let _cmp = CmpLEImpl_i32_i32(num_args, kMaxParams);
    rt::check!(_cmp, V8_Fatal, c"num_args <= kMaxParams");
    let _cmp = CmpLEImpl_i32_i32(num_params, kMaxParams);
    rt::check!(_cmp, V8_Fatal, c"num_params <= kMaxParams");
    let type_ = kWasmF64.to_ValueType();
    let mut types: [ValueType; 11] = [type_, type_, type_, type_, type_, type_, type_, type_, type_, type_, type_];
    let mut sig = Signature::<ValueType>::new(1, num_params as usize, &raw mut types as *const ValueType);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"RunJSSelectAlignTest".as_ptr());
    let _zone = rt::guard(zone);
    // Build the calling code.
    let mut code = vector_JsType::new();
    let _code = rt::guard(&raw mut code);
    for i in 0..num_params {
        let mut buf: [u8; 2] = [kExprLocalGet as u8, i as u8];
        for __i in 0..size_of::<[u8; 2]>() {
            vector_JsType::__Cr_push_back_T_6a5d9(&raw mut code, *(&raw mut buf as *mut u8).add(__i));
        }
    }
    let imported_js_index: u8 = 0;
    {
        let mut buf_2: [u8; 2] = [kExprCallFunction as u8, imported_js_index];
        for __i in 0..size_of::<[u8; 2]>() {
            vector_JsType::__Cr_push_back_T_6a5d9(&raw mut code, *(&raw mut buf_2 as *mut u8).add(__i));
        }
    }
    let end = vector_JsType::size(&raw const code);
    vector_JsType::__Cr_push_back_T_65ae3(&raw mut code, 0);
    // Call different select JS functions.
    for which in 0..num_params {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut import = CreateJSSelector(&raw mut sig, which);
        rt::local!(r, wasm_WasmRunner_2f23b<()>);
        wasm_WasmRunner_2f23b::<()>::ctor_ManuallyImportedJSFunction_ptr(r, tier, &mut &raw mut import);
        let _r = rt::guard(r);
        let t = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        WasmFunctionCompiler::Build(
            t,
            base_VectorOf_T_usize_249_a1b3f::<u8>(vector_JsType::data(&raw mut code), end).to_Vector_const_u8_u8(),
        );
        let mut args: [DirectHandle<Object>; 10] = [
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 0),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 1),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 2),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 3),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 4),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 5),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 6),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 7),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 8),
            )),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 9),
            )),
        ];
        let nan: f64 = f64::NAN;
        let expected: f64 = if which < num_args { PredictableInputValues::arg_d(&raw mut inputs, which) } else { nan };
        WasmRunnerBase::CheckCallApplyViaJS(
            r as *mut WasmRunnerBase,
            expected,
            WasmFunctionCompiler::function_index(t),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut args as *const DirectHandle<Object>,
                num_args as usize,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_0(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e441);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    420,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                420,
            ),
            unique_ptr_e441::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test>::internal_new_7fbe6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_0(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7b08);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    420,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                420,
            ),
            unique_ptr_7b08::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test>::internal_new_b997e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelectAlign_0(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectAlignTest(execution_tier, 0, 1);
    RunJSSelectAlignTest(execution_tier, 0, 2);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_1(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a449);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                426,
            ),
            unique_ptr_a449::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test>::internal_new_daf8c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_1(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b1a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                426,
            ),
            unique_ptr_4b1a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test>::internal_new_3a2e5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelectAlign_1(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectAlignTest(execution_tier, 1, 2);
    RunJSSelectAlignTest(execution_tier, 1, 3);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_2(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc7e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                432,
            ),
            unique_ptr_dc7e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test>::internal_new_8dfc6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_2(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6205);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                432,
            ),
            unique_ptr_6205::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test>::internal_new_8d7cc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelectAlign_2(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectAlignTest(execution_tier, 2, 3);
    RunJSSelectAlignTest(execution_tier, 2, 4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_3(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_903e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    438,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                438,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                438,
            ),
            unique_ptr_903e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test>::internal_new_dd2b0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_3(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d982);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    438,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                438,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                438,
            ),
            unique_ptr_d982::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test>::internal_new_10803(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelectAlign_3(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectAlignTest(execution_tier, 3, 3);
    RunJSSelectAlignTest(execution_tier, 3, 4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_4(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1606);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    444,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                444,
            ),
            unique_ptr_1606::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test>::internal_new_9524c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_4(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a88e_6a88e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    444,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                444,
            ),
            __Cr_unique_ptr_a88e_6a88e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test>::internal_new_b8226(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelectAlign_4(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectAlignTest(execution_tier, 4, 3);
    RunJSSelectAlignTest(execution_tier, 4, 4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_7(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0dfa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                450,
            ),
            unique_ptr_0dfa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test>::internal_new_09d01(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_7(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ca64);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                450,
            ),
            unique_ptr_ca64::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test>::internal_new_ef28d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelectAlign_7(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectAlignTest(execution_tier, 7, 3);
    RunJSSelectAlignTest(execution_tier, 7, 4);
    RunJSSelectAlignTest(execution_tier, 7, 4);
    RunJSSelectAlignTest(execution_tier, 7, 4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_8(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e770);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                458,
            ),
            unique_ptr_e770::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test>::internal_new_c8a70(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_8(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_801e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                458,
            ),
            unique_ptr_801e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test>::internal_new_18da2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelectAlign_8(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectAlignTest(execution_tier, 8, 5);
    RunJSSelectAlignTest(execution_tier, 8, 6);
    RunJSSelectAlignTest(execution_tier, 8, 7);
    RunJSSelectAlignTest(execution_tier, 8, 8);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_9(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ca8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    466,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                466,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                466,
            ),
            unique_ptr_4ca8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test>::internal_new_e0b90(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_9(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c036);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    466,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                466,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                466,
            ),
            unique_ptr_c036::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test>::internal_new_a1f38(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelectAlign_9(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectAlignTest(execution_tier, 9, 6);
    RunJSSelectAlignTest(execution_tier, 9, 7);
    RunJSSelectAlignTest(execution_tier, 9, 8);
    RunJSSelectAlignTest(execution_tier, 9, 9);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_10(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c653);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                474,
            ),
            unique_ptr_c653::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test>::internal_new_f5348(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_JSSelectAlign_10_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_JSSelectAlign_10(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9a5b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                474,
            ),
            unique_ptr_9a5b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test>>(
                    TestFactoryImpl::<RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test>::internal_new_44eac(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_JSSelectAlign_10_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_JSSelectAlign_10(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::InitIsolateOnce();
    RunJSSelectAlignTest(execution_tier, 10, 7);
    RunJSSelectAlignTest(execution_tier, 10, 8);
    RunJSSelectAlignTest(execution_tier, 10, 9);
    RunJSSelectAlignTest(execution_tier, 10, 10);
}

// Set up a test with an import, so we can return call it.
// Create a javascript function that returns left or right arguments
// depending on the value of the third argument
// function (a,b,c){ if(c)return a; return b; }

pub unsafe fn RunPickerTest(tier: TestExecutionTier, indirect: bool) {
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sigs = rt::room!(TestSignatures);
    let source: *const i8 = c"(function(a,b,c) { if(c)return a; return b; })".as_ptr();
    let js_function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
        Utils::OpenDirectHandle_Function_ptr(
            Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(source))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::i_iii(), js_function };
    rt::local!(r, wasm_WasmRunner_97b6d<i32, i32>);
    wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_ManuallyImportedJSFunction_ptr_TestExecutionTier_ManuallyImportedJSFunction_pt_56ca0(r, tier, &mut &raw mut import);
    let _r = rt::guard(r);
    let js_index: u32 = 0;
    let left: i32 = -2;
    let right: i32 = 3;
    let rc_fn = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_i(), c"rc".as_ptr());
    if indirect {
        let sig_index = TestingModuleBuilder::AddSignature(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            TestSignatures::i_iii(),
        );
        let mut indirect_function_table: [u16; 1] = [js_index as u16];
        TestingModuleBuilder::AddIndirectFunctionTable(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            &raw mut indirect_function_table as *const u16,
            rt::len(&raw const indirect_function_table) as u32,
            kWasmFuncRef.base.to_ValueType(),
        );
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            rc_fn,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    ((left & ((1 << 7) - 1)) | 0x80) as u8,
                    (((left >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((left >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((left >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((left >> 28) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    ((right & ((1 << 7) - 1)) | 0x80) as u8,
                    (((right >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((right >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((right >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((right >> 28) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprI32Const as u8,
                    ((js_index & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                    (((js_index as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((js_index as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((js_index as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((js_index as i32 >> 28) & ((1 << 7) - 1)) as u8,
                    kExprReturnCallIndirect as u8,
                    ToByte_ModuleTypeIndex(sig_index),
                    0u8,
                ] as *const [u8; 23] as *const u8,
                __size_: 23,
            },
        );
    } else {
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            rc_fn,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    ((left & ((1 << 7) - 1)) | 0x80) as u8,
                    (((left >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((left >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((left >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((left >> 28) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    ((right & ((1 << 7) - 1)) | 0x80) as u8,
                    (((right >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((right >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((right >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((right >> 28) & ((1 << 7) - 1)) as u8,
                    kExprLocalGet as u8,
                    0,
                    kExprReturnCall as u8,
                    js_index as u8,
                ] as *const [u8; 16] as *const u8,
                __size_: 16,
            },
        );
    }
    let mut args_left: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::internal_new_T_674_84c5b::<
        internal_Union_e13b5<Smi, HeapNumber>,
    >(FactoryBase::<Factory>::NewNumber::<0>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        1.0,
    ))];
    WasmRunnerBase::CheckCallApplyViaJS(
        r as *mut WasmRunnerBase,
        left as f64,
        WasmFunctionCompiler::function_index(rc_fn),
        base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args_left)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    );
    let mut args_right: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::internal_new_T_674_84c5b::<
        internal_Union_e13b5<Smi, HeapNumber>,
    >(FactoryBase::<Factory>::NewNumber::<0>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        0.0,
    ))];
    WasmRunnerBase::CheckCallApplyViaJS(
        r as *mut WasmRunnerBase,
        right as f64,
        WasmFunctionCompiler::function_index(rc_fn),
        base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args_right)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test_vtable {
        destroy: RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_ReturnCallImportedFunction(test_execution_tier::kLiftoff); }
}

pub static RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test_test_info_() {
    *RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e66);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_ReturnCallImportedFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    531,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                531,
            ),
            unique_ptr_1e66::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test>,
                >(TestFactoryImpl::<
                    RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test,
                >::internal_new_17cd1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmLiftoff_Run_ReturnCallImportedFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test),
    pub delete: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test),
    pub SetUp: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test),
    pub TearDown: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test),
    pub TestBody: unsafe fn(*mut RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test),
    pub Setup: unsafe fn(
        *mut RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test_vtable {
        destroy: RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test::dtor,
        delete: |p0| unsafe {
            RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Run_ReturnCallImportedFunction(test_execution_tier::kTurbofan); }
}

pub static RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test_test_info_() {
    *RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_78c6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_ReturnCallImportedFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    531,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                531,
            ),
            unique_ptr_78c6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test>,
                >(TestFactoryImpl::<
                    RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test,
                >::internal_new_8a8b5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmJsTest_RunWasmTurbofan_Run_ReturnCallImportedFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Run_ReturnCallImportedFunction(execution_tier: TestExecutionTier) {
    RunPickerTest(execution_tier, false);
}
