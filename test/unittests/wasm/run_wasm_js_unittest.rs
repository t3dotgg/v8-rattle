// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-js-unittest.cc

use crate::include::v8_local_handle::Local_Function;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::span::span_i8;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpLEImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::macros::bit_cast_usize_f64;
use crate::src::base::strings::SNPrintF;
use crate::src::base::vector::{
    VectorOf_u8, Vector_const_DirectHandle_Object,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69,
};
use crate::src::codegen::signature::FunctionSig;
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::copies::lib::array::array_i8_256;
use crate::src::copies::lib::initializer_list::initializer_list_const_u8;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Object, HandleScope};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::Cast_JSFunction_d281;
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
    ManuallyImportedJSFunction, TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase,
    test_execution_tier,
};
use crate::test_::shared::copies::test_::common::wasm::wasm_run_utils::CommonWasmRunner_i32_i32_i32;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_0409_712_a0409, __Cr_make_unique_0e30_712_40e30, __Cr_make_unique_0f79_712_30f79,
    __Cr_make_unique_1c24_712_11c24, __Cr_make_unique_26bb_712_226bb, __Cr_make_unique_2b48_712_d29b0937c3652b48,
    __Cr_make_unique_4e1c_712_990f478e2a124e1c, __Cr_make_unique_60df_712_660df, __Cr_make_unique_6157_712_e6157,
    __Cr_make_unique_77d3_712_c77d3, __Cr_make_unique_7a8c_712_97a8c, __Cr_make_unique_9ae8_712_19ae8,
    __Cr_make_unique_bcec_712_6bcec, __Cr_make_unique_f8fe_712_df8fe, __Cr_unique_ptr_0431_c0431,
    __Cr_unique_ptr_1696_71696, __Cr_unique_ptr_40cc_540cc, __Cr_unique_ptr_4ea3_44ea3, __Cr_unique_ptr_657e_e657e,
    __Cr_unique_ptr_a88e_6a88e, __Cr_unique_ptr_a9b4_ca9b4, __Cr_unique_ptr_aacf_4aacf, __Cr_unique_ptr_c2ff_ac2ff,
    __Cr_unique_ptr_cf9d_3cf9d, __Cr_unique_ptr_d74a_ed74a, __Cr_unique_ptr_e36a_ce36a, make_unique_02fc,
    make_unique_03e1, make_unique_03ed, make_unique_044e, make_unique_07f3, make_unique_0834, make_unique_0f74,
    make_unique_10fb, make_unique_125b, make_unique_1676, make_unique_18b7, make_unique_1a45, make_unique_1d56,
    make_unique_24c4, make_unique_252c, make_unique_2930, make_unique_3cef, make_unique_3d23, make_unique_4a7a,
    make_unique_4ec9, make_unique_50a4, make_unique_58f9, make_unique_5d29, make_unique_6142, make_unique_62c8,
    make_unique_6354, make_unique_66fe, make_unique_6c2c, make_unique_6daa, make_unique_6def, make_unique_6fbf,
    make_unique_7063, make_unique_772a, make_unique_85ca, make_unique_8aaa, make_unique_8be4, make_unique_8e1d,
    make_unique_8e6a, make_unique_9c01, make_unique_a39b, make_unique_a4aa, make_unique_ab35, make_unique_bdf7,
    make_unique_be6c, make_unique_c28a, make_unique_c34d, make_unique_ca25, make_unique_cdd2, make_unique_ce5e,
    make_unique_d30d, make_unique_d3c8, make_unique_d6bf, make_unique_d722, make_unique_d72c, make_unique_df17,
    make_unique_df24, make_unique_e086, make_unique_e40f, make_unique_e48f, make_unique_ebe5, make_unique_edca,
    make_unique_f3bb, make_unique_f420, make_unique_f7ac, make_unique_f80e, make_unique_f927, unique_ptr_013c,
    unique_ptr_0345, unique_ptr_06e5, unique_ptr_09a6, unique_ptr_0dfa, unique_ptr_0f56, unique_ptr_139b,
    unique_ptr_1606, unique_ptr_1d3c, unique_ptr_1e66, unique_ptr_2134, unique_ptr_2f35, unique_ptr_3552,
    unique_ptr_3ae5, unique_ptr_444a, unique_ptr_47cc, unique_ptr_4b1a, unique_ptr_4ca8, unique_ptr_565b,
    unique_ptr_61c1, unique_ptr_6205, unique_ptr_6385, unique_ptr_63e4, unique_ptr_722d, unique_ptr_730c,
    unique_ptr_7389, unique_ptr_75de, unique_ptr_7651, unique_ptr_76dd, unique_ptr_78c6, unique_ptr_7b08,
    unique_ptr_7bb7, unique_ptr_801e, unique_ptr_8958, unique_ptr_8c9f, unique_ptr_903e, unique_ptr_9a5b,
    unique_ptr_9aa9, unique_ptr_9d63, unique_ptr_9e28, unique_ptr_a042, unique_ptr_a23b, unique_ptr_a449,
    unique_ptr_a872, unique_ptr_b5d6, unique_ptr_b696, unique_ptr_b9d0, unique_ptr_c036, unique_ptr_c572,
    unique_ptr_c653, unique_ptr_ca64, unique_ptr_cc3a, unique_ptr_d5a5, unique_ptr_d982, unique_ptr_dc7a,
    unique_ptr_dc7e, unique_ptr_e18e, unique_ptr_e1eb, unique_ptr_e441, unique_ptr_e770, unique_ptr_e96b,
    unique_ptr_ebf0, unique_ptr_eca5, unique_ptr_eda5, unique_ptr_f03d, unique_ptr_f586, unique_ptr_fd07,
    unique_ptr_fe9b,
};
use crate::test_::unittests::copies::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_f32_f32_f32, CommonWasmRunner_f64_f64_f64, CommonWasmRunner_i32_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, SuiteApiResolver_WasmExecutionTestBase,
};
use crate::test_::unittests::wasm::wasm_runner::{
    CompileRun, WasmExecutionTestBase, WasmRunner_f32_f32_f32, WasmRunner_f64_f64_f64, WasmRunner_i32_i32,
    WasmRunner_i32_i32_i32, WasmRunner_void,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// A helper for generating predictable but unique argument values that
// are easy to debug (e.g. with misaligned stacks).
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

pub unsafe fn CreateJSSelector(sig: *mut FunctionSig, which: i32) -> ManuallyImportedJSFunction {
    let kMaxParams: i32 = 11;
    let _cmp = CmpLTImpl_i32_i32(which, FunctionSig::parameter_count(sig) as i32);
    rt::check!(_cmp, V8_Fatal, c"which < static_cast<int>(sig->parameter_count())");
    let _cmp = CmpLTImpl_i32_i32(FunctionSig::parameter_count(sig) as i32, kMaxParams);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int>(sig->parameter_count()) < kMaxParams");
    rt::large!(source, array_i8_256);
    let param = (b'a' as i32).wrapping_add(which) as i8;
    SNPrintF(
        span_i8::new_i8_256(source),
        c"(function(%s) { return %c; })".as_ptr(),
        rt::va!(*(CreateJSSelector_formals.p() as *mut *const i8).add(FunctionSig::parameter_count(sig)), param as i32),
    );
    let js_function = Cast_JSFunction_d281(
        Utils::OpenDirectHandle_Function_ptr(
            Local_Function::op_deref(&Local_Function::Cast_Value(CompileRun(array_i8_256::data(source)))),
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_63e4);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_Int32Sub_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                73,
            ),
            unique_ptr_63e4::release({
                *t_4.p() = make_unique_3d23();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d3c);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_Int32Sub_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                73,
            ),
            unique_ptr_1d3c::release({
                *t_4.p() = make_unique_f7ac();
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
    rt::large!(r, WasmRunner_i32_i32_i32);
    WasmRunner_i32_i32_i32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI32Sub as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    CommonWasmRunner_i32_i32_i32::CheckCallViaJS(r as *mut CommonWasmRunner_i32_i32_i32, 33.0, 44, 11);
    CommonWasmRunner_i32_i32_i32::CheckCallViaJS(r as *mut CommonWasmRunner_i32_i32_i32, -8723487.0, -8000000, 723487);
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e28);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_Float32Div_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_9e28::release({
                *t_4.p() = __Cr_make_unique_77d3_712_c77d3();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_444a);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_Float32Div_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_444a::release({
                *t_4.p() = make_unique_1a45();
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
    rt::large!(r, WasmRunner_f32_f32_f32);
    WasmRunner_f32_f32_f32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c2ff_ac2ff);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_Float64Add_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                89,
            ),
            __Cr_unique_ptr_c2ff_ac2ff::release({
                *t_4.p() = make_unique_d722();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7389);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_Float64Add_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_7389::release({
                *t_4.p() = make_unique_85ca();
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
    rt::large!(r, WasmRunner_f64_f64_f64);
    WasmRunner_f64_f64_f64::ctor(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprF64Add as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    CommonWasmRunner_f64_f64_f64::CheckCallViaJS(r as *mut CommonWasmRunner_f64_f64_f64, 3.0, 2.0, 1.0);
    CommonWasmRunner_f64_f64_f64::CheckCallViaJS(r as *mut CommonWasmRunner_f64_f64_f64, -5.5, -5.25, -0.25);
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ae5);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_I32Popcount_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_3ae5::release({
                *t_4.p() = __Cr_make_unique_4e1c_712_990f478e2a124e1c();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f35);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_I32Popcount_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_2f35::release({
                *t_4.p() = make_unique_03ed();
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
    rt::large!(r, WasmRunner_i32_i32);
    WasmRunner_i32_i32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[kExprLocalGet as u8, 0, kExprI32Popcnt as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    CommonWasmRunner_i32_i32::CheckCallViaJS(r as *mut CommonWasmRunner_i32_i32, 2.0, 9);
    CommonWasmRunner_i32_i32::CheckCallViaJS(r as *mut CommonWasmRunner_i32_i32, 3.0, 11);
    CommonWasmRunner_i32_i32::CheckCallViaJS(r as *mut CommonWasmRunner_i32_i32, 6.0, 0x3F);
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_09a6);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_CallJS_Add_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_09a6::release({
                *t_4.p() = make_unique_8be4();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8958);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_CallJS_Add_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_8958::release({
                *t_4.p() = __Cr_make_unique_0409_712_a0409();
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
    let js_function = Cast_JSFunction_d281(
        Utils::OpenDirectHandle_Function_ptr(
            Local_Function::op_deref(&Local_Function::Cast_Value(CompileRun(source))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::i_i(), js_function };
    rt::large!(r, WasmRunner_i32_i32);
    WasmRunner_i32_i32::ctor_ManuallyImportedJSFunction_ptr(r, execution_tier, &mut &raw mut import);
    let _r = rt::guard(r);
    let js_index: u32 = 0;
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[kExprLocalGet as u8, 0, kExprCallFunction as u8, js_index as u8] as *const [u8; 4] as *const u8,
            __size_: 4,
        },
    );
    CommonWasmRunner_i32_i32::CheckCallViaJS(r as *mut CommonWasmRunner_i32_i32, 101.0, 2);
    CommonWasmRunner_i32_i32::CheckCallViaJS(r as *mut CommonWasmRunner_i32_i32, 199.0, 100);
    CommonWasmRunner_i32_i32::CheckCallViaJS(r as *mut CommonWasmRunner_i32_i32, -666666801.0, -666666900);
}

pub unsafe fn RunJSSelectTest(tier: TestExecutionTier, which: i32) {
    let kMaxParams: i32 = 8;
    let mut inputs = PredictableInputValues::new(0x100);
    let type_: ValueType = kWasmF64.to_ValueType();
    let mut types: [ValueType; 9] = [type_, type_, type_, type_, type_, type_, type_, type_, type_];
    for num_params in which.wrapping_add(1)..kMaxParams {
        let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::InitIsolateOnce()));
        let mut sig = FunctionSig::new(1, num_params as usize, &raw mut types as *const ValueType);
        let mut import = CreateJSSelector(&raw mut sig, which);
        rt::large!(r, WasmRunner_void);
        WasmRunner_void::ctor_ManuallyImportedJSFunction_ptr(r, tier, &mut &raw mut import);
        let _r = rt::guard(r);
        let js_index: u32 = 0;
        let t: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        {
            let mut code = vector_u8::new();
            let _code = rt::guard(&raw mut code);
            for i in 0..num_params {
                let mut buf: [u8; 9] = [
                    kExprF64Const as u8,
                    bit_cast_usize_f64(&PredictableInputValues::arg_d(&raw mut inputs, i)) as u8,
                    (bit_cast_usize_f64(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 8) as u8,
                    (bit_cast_usize_f64(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 16) as u8,
                    (bit_cast_usize_f64(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 24) as u8,
                    (bit_cast_usize_f64(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 32) as u8,
                    (bit_cast_usize_f64(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 40) as u8,
                    (bit_cast_usize_f64(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 48) as u8,
                    (bit_cast_usize_f64(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 56) as u8,
                ];
                for __i in 0..size_of::<[u8; 9]>() {
                    vector_u8::__Cr_push_back_u8_ref_b487e(&raw mut code, (&raw mut buf as *mut u8).add(__i));
                }
            }
            {
                let mut buf_2: [u8; 2] = [kExprCallFunction as u8, js_index as u8];
                for __i in 0..size_of::<[u8; 2]>() {
                    vector_u8::__Cr_push_back_u8_ref_b487e(&raw mut code, (&raw mut buf_2 as *mut u8).add(__i));
                }
            }
            let end = vector_u8::size(&raw const code);
            vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut code, &mut 0);
            WasmFunctionCompiler::Build(t, VectorOf_u8(vector_u8::data(&raw mut code), end).to_Vector_const_u8_u8());
        }
        let expected = PredictableInputValues::arg_d(&raw mut inputs, which);
        WasmRunnerBase::CheckCallApplyViaJS(
            r as *mut WasmRunnerBase,
            expected,
            WasmFunctionCompiler::function_index(t),
            Vector_const_DirectHandle_Object::new(),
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_722d);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_722d::release({
                *t_4.p() = make_unique_d6bf();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_730c);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_730c::release({
                *t_4.p() = make_unique_02fc();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7651);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_7651::release({
                *t_4.p() = make_unique_03e1();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe9b);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_fe9b::release({
                *t_4.p() = make_unique_d72c();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a042);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                168,
            ),
            unique_ptr_a042::release({
                *t_4.p() = make_unique_a39b();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4ea3_44ea3);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                168,
            ),
            __Cr_unique_ptr_4ea3_44ea3::release({
                *t_4.p() = make_unique_f420();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd07);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    173,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                173,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                173,
            ),
            unique_ptr_fd07::release({
                *t_4.p() = make_unique_58f9();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b5d6);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    173,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                173,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                173,
            ),
            unique_ptr_b5d6::release({
                *t_4.p() = make_unique_ce5e();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_40cc_540cc);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                178,
            ),
            __Cr_unique_ptr_40cc_540cc::release({
                *t_4.p() = make_unique_f80e();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9aa9);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_9aa9::release({
                *t_4.p() = __Cr_make_unique_2b48_712_d29b0937c3652b48();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e96b);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                183,
            ),
            unique_ptr_e96b::release({
                *t_4.p() = make_unique_1676();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c572);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                183,
            ),
            unique_ptr_c572::release({
                *t_4.p() = make_unique_c34d();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d5a5);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                188,
            ),
            unique_ptr_d5a5::release({
                *t_4.p() = __Cr_make_unique_1c24_712_11c24();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc3a);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                188,
            ),
            unique_ptr_cc3a::release({
                *t_4.p() = __Cr_make_unique_0f79_712_30f79();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cf9d_3cf9d);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelect_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                193,
            ),
            __Cr_unique_ptr_cf9d_3cf9d::release({
                *t_4.p() = make_unique_ab35();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_565b);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelect_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                193,
            ),
            unique_ptr_565b::release({
                *t_4.p() = make_unique_ca25();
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
        let type_: ValueType = kWasmF64.to_ValueType();
        let mut types: [ValueType; 9] = [type_, type_, type_, type_, type_, type_, type_, type_, type_];
        let sig = FunctionSig::new(1, num_params as usize, &raw mut types as *const ValueType);
        rt::large!(r, WasmRunner_void);
        WasmRunner_void::ctor(r, tier);
        let _r = rt::guard(r);
        let t: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            t,
            initializer_list_const_u8 {
                __begin_: &[kExprLocalGet as u8, which as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let mut args: [DirectHandle_Object; 8] = [
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 0),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 1),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 2),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 3),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 4),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 5),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 6),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 7),
            )),
        ];
        let expected = PredictableInputValues::arg_d(&raw mut inputs, which);
        WasmRunnerBase::CheckCallApplyViaJS(
            r as *mut WasmRunnerBase,
            expected,
            WasmFunctionCompiler::function_index(t),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut args as *const DirectHandle_Object,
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f56);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    228,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                228,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                228,
            ),
            unique_ptr_0f56::release({
                *t_4.p() = make_unique_f927();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0345);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    228,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                228,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                228,
            ),
            unique_ptr_0345::release({
                *t_4.p() = make_unique_1d56();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_06e5);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    233,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                233,
            ),
            unique_ptr_06e5::release({
                *t_4.p() = make_unique_0f74();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc7a);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    233,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                233,
            ),
            unique_ptr_dc7a::release({
                *t_4.p() = make_unique_18b7();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a9b4_ca9b4);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    238,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                238,
            ),
            __Cr_unique_ptr_a9b4_ca9b4::release({
                *t_4.p() = make_unique_6def();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e1eb);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    238,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                238,
            ),
            unique_ptr_e1eb::release({
                *t_4.p() = make_unique_6142();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_75de);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_75de::release({
                *t_4.p() = __Cr_make_unique_9ae8_712_19ae8();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1696_71696);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                243,
            ),
            __Cr_unique_ptr_1696_71696::release({
                *t_4.p() = make_unique_7063();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eda5);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                248,
            ),
            unique_ptr_eda5::release({
                *t_4.p() = make_unique_df24();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d74a_ed74a);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                248,
            ),
            __Cr_unique_ptr_d74a_ed74a::release({
                *t_4.p() = make_unique_8aaa();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3552);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                253,
            ),
            unique_ptr_3552::release({
                *t_4.p() = make_unique_0834();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0431_c0431);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                253,
            ),
            __Cr_unique_ptr_0431_c0431::release({
                *t_4.p() = make_unique_4ec9();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a872);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                258,
            ),
            unique_ptr_a872::release({
                *t_4.p() = __Cr_make_unique_7a8c_712_97a8c();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_47cc);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                258,
            ),
            unique_ptr_47cc::release({
                *t_4.p() = make_unique_cdd2();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f03d);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelect_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    263,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                263,
            ),
            unique_ptr_f03d::release({
                *t_4.p() = make_unique_07f3();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e18e);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelect_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    263,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                263,
            ),
            unique_ptr_e18e::release({
                *t_4.p() = make_unique_6fbf();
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
    let type_: ValueType = kWasmF64.to_ValueType();
    let mut types: [ValueType; 11] = [type_, type_, type_, type_, type_, type_, type_, type_, type_, type_, type_];
    let sig = FunctionSig::new(1, num_params as usize, &raw mut types as *const ValueType);
    for which in 0..num_params {
        rt::large!(r, WasmRunner_void);
        WasmRunner_void::ctor(r, tier);
        let _r = rt::guard(r);
        let t: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            t,
            initializer_list_const_u8 {
                __begin_: &[kExprLocalGet as u8, which as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let mut args: [DirectHandle_Object; 10] = [
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 0),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 1),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 2),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 3),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 4),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 5),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 6),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 7),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 8),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 9),
            )),
        ];
        let nan: f64 = f64::NAN;
        let expected: f64 = if which < num_args { PredictableInputValues::arg_d(&raw mut inputs, which) } else { nan };
        WasmRunnerBase::CheckCallApplyViaJS(
            r as *mut WasmRunnerBase,
            expected,
            WasmFunctionCompiler::function_index(t),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut args as *const DirectHandle_Object,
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f586);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                303,
            ),
            unique_ptr_f586::release({
                *t_4.p() = make_unique_6c2c();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2134);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                303,
            ),
            unique_ptr_2134::release({
                *t_4.p() = make_unique_edca();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9d63);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                309,
            ),
            unique_ptr_9d63::release({
                *t_4.p() = make_unique_ebe5();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7bb7);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                309,
            ),
            unique_ptr_7bb7::release({
                *t_4.p() = make_unique_c28a();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_139b);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    315,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                315,
            ),
            unique_ptr_139b::release({
                *t_4.p() = make_unique_3cef();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_61c1);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    315,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                315,
            ),
            unique_ptr_61c1::release({
                *t_4.p() = make_unique_bdf7();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ebf0);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    321,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                321,
            ),
            unique_ptr_ebf0::release({
                *t_4.p() = make_unique_6354();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_aacf_4aacf);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    321,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                321,
            ),
            __Cr_unique_ptr_aacf_4aacf::release({
                *t_4.p() = make_unique_66fe();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_657e_e657e);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    327,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                327,
            ),
            __Cr_unique_ptr_657e_e657e::release({
                *t_4.p() = make_unique_252c();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b696);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    327,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                327,
            ),
            unique_ptr_b696::release({
                *t_4.p() = make_unique_2930();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eca5);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                333,
            ),
            unique_ptr_eca5::release({
                *t_4.p() = __Cr_make_unique_f8fe_712_df8fe();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a23b);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                333,
            ),
            unique_ptr_a23b::release({
                *t_4.p() = __Cr_make_unique_60df_712_660df();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b9d0);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                340,
            ),
            unique_ptr_b9d0::release({
                *t_4.p() = make_unique_044e();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e36a_ce36a);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                340,
            ),
            __Cr_unique_ptr_e36a_ce36a::release({
                *t_4.p() = make_unique_5d29();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8c9f);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_8c9f::release({
                *t_4.p() = __Cr_make_unique_bcec_712_6bcec();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76dd);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                348,
            ),
            unique_ptr_76dd::release({
                *t_4.p() = make_unique_df17();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6385);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                356,
            ),
            unique_ptr_6385::release({
                *t_4.p() = make_unique_4a7a();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_013c);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                356,
            ),
            unique_ptr_013c::release({
                *t_4.p() = make_unique_8e1d();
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
    let type_: ValueType = kWasmF64.to_ValueType();
    let mut types: [ValueType; 11] = [type_, type_, type_, type_, type_, type_, type_, type_, type_, type_, type_];
    let mut sig = FunctionSig::new(1, num_params as usize, &raw mut types as *const ValueType);
    let mut allocator = rt::room!(AccountingAllocator);
    AccountingAllocator::ctor(&raw mut allocator);
    let _allocator = rt::guard(&raw mut allocator);
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, &raw mut allocator, c"RunJSSelectAlignTest".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    // Build the calling code.
    let mut code = vector_u8::new();
    let _code = rt::guard(&raw mut code);
    for i in 0..num_params {
        let mut buf: [u8; 2] = [kExprLocalGet as u8, i as u8];
        for __i in 0..size_of::<[u8; 2]>() {
            vector_u8::__Cr_push_back_u8_ref_b487e(&raw mut code, (&raw mut buf as *mut u8).add(__i));
        }
    }
    let imported_js_index: u8 = 0;
    {
        let mut buf_2: [u8; 2] = [kExprCallFunction as u8, imported_js_index];
        for __i in 0..size_of::<[u8; 2]>() {
            vector_u8::__Cr_push_back_u8_ref_b487e(&raw mut code, (&raw mut buf_2 as *mut u8).add(__i));
        }
    }
    let end = vector_u8::size(&raw const code);
    vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut code, &mut 0);
    // Call different select JS functions.
    for which in 0..num_params {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut import = CreateJSSelector(&raw mut sig, which);
        rt::large!(r, WasmRunner_void);
        WasmRunner_void::ctor_ManuallyImportedJSFunction_ptr(r, tier, &mut &raw mut import);
        let _r = rt::guard(r);
        let t: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        WasmFunctionCompiler::Build(t, VectorOf_u8(vector_u8::data(&raw mut code), end).to_Vector_const_u8_u8());
        let mut args: [DirectHandle_Object; 10] = [
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 0),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 1),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 2),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 3),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 4),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 5),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 6),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 7),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 8),
            )),
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                factory as *mut FactoryBase_Factory,
                PredictableInputValues::arg_d(&raw mut inputs, 9),
            )),
        ];
        let nan: f64 = f64::NAN;
        let expected: f64 = if which < num_args { PredictableInputValues::arg_d(&raw mut inputs, which) } else { nan };
        WasmRunnerBase::CheckCallApplyViaJS(
            r as *mut WasmRunnerBase,
            expected,
            WasmFunctionCompiler::function_index(t),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut args as *const DirectHandle_Object,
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e441);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    420,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                420,
            ),
            unique_ptr_e441::release({
                *t_4.p() = make_unique_6daa();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7b08);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    420,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                420,
            ),
            unique_ptr_7b08::release({
                *t_4.p() = make_unique_a4aa();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a449);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                426,
            ),
            unique_ptr_a449::release({
                *t_4.p() = make_unique_e40f();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b1a);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                426,
            ),
            unique_ptr_4b1a::release({
                *t_4.p() = make_unique_125b();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc7e);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                432,
            ),
            unique_ptr_dc7e::release({
                *t_4.p() = make_unique_62c8();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6205);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                432,
            ),
            unique_ptr_6205::release({
                *t_4.p() = __Cr_make_unique_0e30_712_40e30();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_903e);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    438,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                438,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                438,
            ),
            unique_ptr_903e::release({
                *t_4.p() = make_unique_be6c();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d982);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    438,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                438,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                438,
            ),
            unique_ptr_d982::release({
                *t_4.p() = make_unique_d30d();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1606);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    444,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                444,
            ),
            unique_ptr_1606::release({
                *t_4.p() = make_unique_f3bb();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a88e_6a88e);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    444,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                444,
            ),
            __Cr_unique_ptr_a88e_6a88e::release({
                *t_4.p() = make_unique_9c01();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0dfa);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                450,
            ),
            unique_ptr_0dfa::release({
                *t_4.p() = make_unique_e48f();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ca64);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                450,
            ),
            unique_ptr_ca64::release({
                *t_4.p() = make_unique_50a4();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e770);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                458,
            ),
            unique_ptr_e770::release({
                *t_4.p() = make_unique_772a();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_801e);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                458,
            ),
            unique_ptr_801e::release({
                *t_4.p() = __Cr_make_unique_6157_712_e6157();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ca8);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    466,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                466,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                466,
            ),
            unique_ptr_4ca8::release({
                *t_4.p() = make_unique_24c4();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c036);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    466,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                466,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                466,
            ),
            unique_ptr_c036::release({
                *t_4.p() = __Cr_make_unique_26bb_712_226bb();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c653);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                474,
            ),
            unique_ptr_c653::release({
                *t_4.p() = make_unique_d3c8();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9a5b);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                474,
            ),
            unique_ptr_9a5b::release({
                *t_4.p() = make_unique_8e6a();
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

pub unsafe fn RunPickerTest(tier: TestExecutionTier, indirect: bool) {
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sigs = rt::room!(TestSignatures);
    let source: *const i8 = c"(function(a,b,c) { if(c)return a; return b; })".as_ptr();
    let js_function = Cast_JSFunction_d281(
        Utils::OpenDirectHandle_Function_ptr(
            Local_Function::op_deref(&Local_Function::Cast_Value(CompileRun(source))),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::i_iii(), js_function };
    rt::large!(r, WasmRunner_i32_i32);
    WasmRunner_i32_i32::ctor_ManuallyImportedJSFunction_ptr(r, tier, &mut &raw mut import);
    let _r = rt::guard(r);
    let js_index: u32 = 0;
    let left: i32 = -2;
    let right: i32 = 3;
    let rc_fn: *mut WasmFunctionCompiler =
        WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_i(), c"rc".as_ptr());
    if indirect {
        let sig_index = TestingModuleBuilder::AddSignature(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            TestSignatures::i_iii(),
        );
        let mut indirect_function_table: [u16; 1] = [js_index as u16];
        TestingModuleBuilder::AddIndirectFunctionTable(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            &raw mut indirect_function_table as *const u16,
            size_of::<[i8; 1]>() as u32,
            kWasmFuncRef.base.to_ValueType(),
        );
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            rc_fn,
            initializer_list_const_u8 {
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
                    ((js_index as i32 & ((1 << 7) - 1)) | 0x80) as u8,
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
            initializer_list_const_u8 {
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
    let mut args_left: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        1.0,
    ))];
    WasmRunnerBase::CheckCallApplyViaJS(
        r as *mut WasmRunnerBase,
        left as f64,
        WasmFunctionCompiler::function_index(rc_fn),
        base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut args_left)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
    );
    let mut args_right: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        0.0,
    ))];
    WasmRunnerBase::CheckCallApplyViaJS(
        r as *mut WasmRunnerBase,
        right as f64,
        WasmFunctionCompiler::function_index(rc_fn),
        base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut args_right)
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e66);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Run_ReturnCallImportedFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    531,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                531,
            ),
            unique_ptr_1e66::release({
                *t_4.p() = make_unique_e086();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_78c6);
        string::ctor_0(t_1.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Run_ReturnCallImportedFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    531,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                531,
            ),
            unique_ptr_78c6::release({
                *t_4.p() = make_unique_10fb();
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
