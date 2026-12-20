// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/finalize.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3dab3, __Cr_unique_ptr_7f51_07f51, __Cr_unique_ptr_f541_cf541, make_unique_T_712,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, wasm_module_builder_import_encoding};
use crate::src::wasm::wasm_opcodes::{kExprLocalGet, kExprReturn};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCapiTest;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_87b83,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::wasm_api::wasm::{
    Extern, Foreign, Func, FuncType, Instance, Module, Ref, Store, Trap, Val, ValType, destroyer, val_kind, vec,
    vec_unique_ptr_Extern_destroyer, vec_unique_ptr_ValType_destroyer,
};

pub static g_instances_finalized: rt::Global<i32> = rt::Global::new(0);

pub static g_functions_finalized: rt::Global<i32> = rt::Global::new(0);

pub static g_foreigns_finalized: rt::Global<i32> = rt::Global::new(0);

pub static g_modules_finalized: rt::Global<i32> = rt::Global::new(0);

pub const kModuleMagic: i32 = 42;

pub unsafe fn FinalizeInstance(data: *mut rt::c_void) {
    let iteration = data as usize as i32;
    *g_instances_finalized.p() = (*g_instances_finalized.p()).wrapping_add(iteration);
}

pub unsafe fn FinalizeFunction(data: *mut rt::c_void) {
    let iteration = data as usize as i32;
    *g_functions_finalized.p() = (*g_functions_finalized.p()).wrapping_add(iteration);
}

pub unsafe fn FinalizeForeign(data: *mut rt::c_void) {
    let iteration = data as usize as i32;
    *g_foreigns_finalized.p() = (*g_foreigns_finalized.p()).wrapping_add(iteration);
}

pub unsafe fn FinalizeModule(data: *mut rt::c_void) {
    *g_modules_finalized.p() = (*g_modules_finalized.p()).wrapping_add(data as usize as i32);
}

pub unsafe fn RunInStore(store: *mut Store, wire_bytes: base_Vector_d161b<u8>, iterations: i32) {
    let mut binary = rt::room!(vec<i8>);
    vec::<i8>::make_usize_T(&raw mut binary, wire_bytes.size(), wire_bytes.begin() as *mut i8);
    let _binary = rt::guard(&raw mut binary);
    let mut module = Module::make(store, &raw const binary);
    let _module = rt::guard(&raw mut module);
    Ref::set_host_info(module.op_arrow() as *mut Ref, kModuleMagic as usize as *mut rt::c_void, Some(FinalizeModule));
    let mut iteration: i32 = 0;
    while iteration < iterations {
        {
            let finalizer_data = iteration as usize as *mut rt::c_void;
            let mut imports = rt::room!(vec<*mut Extern>);
            vec::<*mut Extern>::wasm_make_uninitialized_usize_5e58d(&raw mut imports, 0);
            let _imports = rt::guard(&raw mut imports);
            let mut instance = Instance::make(
                store,
                module.get(),
                &raw const imports,
                std::ptr::null_mut::<__Cr_unique_ptr_3dab3<Trap, destroyer>>(),
            );
            let _instance = rt::guard(&raw mut instance);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Instance>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"instance.get()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &instance.get(),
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
                            TestPartResult::kNonFatalFailure,
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            Ref::set_host_info(instance.op_arrow() as *mut Ref, finalizer_data, Some(FinalizeInstance));
            let mut func: __Cr_unique_ptr_3dab3<Func, destroyer> = {
                rt::temp!(t_4, vec_unique_ptr_Extern_destroyer);
                Instance::exports(t_4.p(), instance.op_arrow());
                Func::copy(Extern::func(
                    (*vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(t_4.live(), 0)).op_arrow(),
                ))
            };
            let _func = rt::guard(&raw mut func);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_87b83::<Func>(
                    &raw mut gtest_ar,
                    c"func".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const func,
                    &std::ptr::null_mut::<rt::c_void>(),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            55,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                    return;
                }
            }
            Ref::set_host_info(func.op_arrow() as *mut Ref, finalizer_data, Some(FinalizeFunction));
            let mut args = rt::room!(vec<Val>);
            {
                rt::temp!(t_8, Val);
                Val::i32_(t_8.p(), iteration);
                vec::<Val>::make_Val(&raw mut args, t_8.live());
            }
            let _args = rt::guard(&raw mut args);
            let mut results = rt::room!(vec<Val>);
            vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, 1);
            let _results = rt::guard(&raw mut results);
            &mut rt::scoped(Func::call(func.op_arrow(), &raw const args, &raw mut results)).0
                as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"iteration".as_ptr(),
                    c"results[0].i32()".as_ptr(),
                    &raw const iteration,
                    &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            60,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
            let mut foreign = Foreign::make(store);
            let _foreign = rt::guard(&raw mut foreign);
            Ref::set_host_info(foreign.op_arrow() as *mut Ref, finalizer_data, Some(FinalizeForeign));
        }
        iteration = iteration.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_InstanceFinalization_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_InstanceFinalization_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_InstanceFinalization_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_InstanceFinalization_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_InstanceFinalization_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_InstanceFinalization_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_InstanceFinalization_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_InstanceFinalization_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_InstanceFinalization_Test_VTABLE: rt::Const<(
    rt::VTable<WasmCapiTest_InstanceFinalization_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTest_InstanceFinalization_Test_vtable {
        destroy: WasmCapiTest_InstanceFinalization_Test::dtor,
        delete: |p0| unsafe {
            WasmCapiTest_InstanceFinalization_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmCapiTest_InstanceFinalization_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCapiTest_InstanceFinalization_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Add a dummy function: f(x) { return x; }
        let mut code: [u8; 3] = [kExprLocalGet as u8, 0, kExprReturn as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"f".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            &raw mut code as *mut u8,
            size_of::<[u8; 3]>(),
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
        );
        WasmCapiTest::Compile(this as *mut WasmCapiTest);
        *g_instances_finalized.p() = 0;
        *g_functions_finalized.p() = 0;
        *g_foreigns_finalized.p() = 0;
        *g_modules_finalized.p() = 0;
        Ref::set_host_info(
            WasmCapiTest::module(this as *mut WasmCapiTest) as *mut Ref,
            kModuleMagic as usize as *mut rt::c_void,
            Some(FinalizeModule),
        );
        RunInStore(
            WasmCapiTest::store(this as *mut WasmCapiTest),
            WasmCapiTest::wire_bytes(this as *mut WasmCapiTest),
            WasmCapiTest_InstanceFinalization_Test_TestBody_kIterations,
        );
        {
            let mut store2 = Store::make(WasmCapiTest::engine(this as *mut WasmCapiTest));
            let _store2 = rt::guard(&raw mut store2);
            RunInStore(
                store2.get(),
                WasmCapiTest::wire_bytes(this as *mut WasmCapiTest),
                WasmCapiTest_InstanceFinalization_Test_TestBody_kIterations,
            );
        }
        RunInStore(
            WasmCapiTest::store(this as *mut WasmCapiTest),
            WasmCapiTest::wire_bytes(this as *mut WasmCapiTest),
            WasmCapiTest_InstanceFinalization_Test_TestBody_kIterations,
        );
        WasmCapiTest::Shutdown(this as *mut WasmCapiTest);
        // Verify that (1) all finalizers were called, and (2) they passed the
        // correct host data: the loop above sets {i} as data, and the finalizer
        // callbacks add them all up, so the expected value after three rounds is
        // 3 * sum([0, 1, ..., kIterations - 1]), which per Gauss's formula is:
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"g_instances_finalized".as_ptr(),
                c"kExpected".as_ptr(),
                g_instances_finalized.p(),
                WasmCapiTest_InstanceFinalization_Test_TestBody_kExpected_.p(),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // There are two functions per iteration.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"g_functions_finalized".as_ptr(),
                c"kExpected".as_ptr(),
                g_functions_finalized.p(),
                WasmCapiTest_InstanceFinalization_Test_TestBody_kExpected_.p(),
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
                        c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                        95,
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
                c"g_foreigns_finalized".as_ptr(),
                c"kExpected".as_ptr(),
                g_foreigns_finalized.p(),
                WasmCapiTest_InstanceFinalization_Test_TestBody_kExpected_.p(),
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
                        c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                        96,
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
                c"g_modules_finalized".as_ptr(),
                c"4 * kModuleMagic".as_ptr(),
                g_modules_finalized.p(),
                &(4 * kModuleMagic),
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
                        c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_InstanceFinalization_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_InstanceFinalization_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_InstanceFinalization_Test_test_info_() {
    *WasmCapiTest_InstanceFinalization_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_f541_cf541);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"InstanceFinalization".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        69,
                    );
                    t_2.live()
                },
                GetTypeId_WasmCapiTest(),
                SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                    69,
                ),
                SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                    69,
                ),
                __Cr_unique_ptr_f541_cf541::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_InstanceFinalization_Test>>(
                        TestFactoryImpl::<WasmCapiTest_InstanceFinalization_Test>::internal_new_1f2eb(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmCapiTest_InstanceFinalization_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}

pub const WasmCapiTest_InstanceFinalization_Test_TestBody_kIterations: i32 = 10;

/// Verify that (1) all finalizers were called, and (2) they passed the
/// correct host data: the loop above sets {i} as data, and the finalizer
/// callbacks add them all up, so the expected value after three rounds is
/// 3 * sum([0, 1, ..., kIterations - 1]), which per Gauss's formula is:
pub const WasmCapiTest_InstanceFinalization_Test_TestBody_kExpected: i32 = 3
    * (WasmCapiTest_InstanceFinalization_Test_TestBody_kIterations
        * (WasmCapiTest_InstanceFinalization_Test_TestBody_kIterations - 1)
        / 2);

pub static WasmCapiTest_InstanceFinalization_Test_TestBody_kExpected_: rt::Const<i32> =
    rt::Const::new(WasmCapiTest_InstanceFinalization_Test_TestBody_kExpected);

pub unsafe fn CapiFunction(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    let offset = env as usize as i32;
    {
        rt::temp!(t_1, Val);
        Val::i32_(t_1.p(), offset.wrapping_add(Val::i32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 0))));
        let a_2 = t_1.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 0), a_2);
    }
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub static g_host_data_finalized: rt::Global<i32> = rt::Global::new(0);

pub static g_capi_function_finalized: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn FinalizeCapiFunction(data: *mut rt::c_void) {
    let value = data as usize as i32;
    *g_capi_function_finalized.p() = (*g_capi_function_finalized.p()).wrapping_add(value);
}

pub unsafe fn FinalizeHostData(data: *mut rt::c_void) {
    *g_host_data_finalized.p() = (*g_host_data_finalized.p()).wrapping_add(data as usize as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_CapiFunctionLifetimes_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_CapiFunctionLifetimes_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_CapiFunctionLifetimes_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_CapiFunctionLifetimes_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_CapiFunctionLifetimes_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_CapiFunctionLifetimes_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_CapiFunctionLifetimes_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_CapiFunctionLifetimes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_CapiFunctionLifetimes_Test_VTABLE: rt::Const<(
    rt::VTable<WasmCapiTest_CapiFunctionLifetimes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTest_CapiFunctionLifetimes_Test_vtable {
        destroy: WasmCapiTest_CapiFunctionLifetimes_Test::dtor,
        delete: |p0| unsafe {
            WasmCapiTest_CapiFunctionLifetimes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmCapiTest_CapiFunctionLifetimes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCapiTest_CapiFunctionLifetimes_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let func_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"f".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
        WasmModuleBuilder::ExportImportedFunction(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"f".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            func_index as i32,
        );
        WasmCapiTest::Compile(this as *mut WasmCapiTest);
        let mut instance = __Cr_unique_ptr_3dab3::<Instance, destroyer>::new_157();
        let _instance = rt::guard(&raw mut instance);
        let kHostData = 1234usize as *mut rt::c_void;
        let mut base_summand: i32 = 1000;
        {
            // Test that the own<> pointers for Func and FuncType can go out of scope
            // without affecting the ability of the Func to be called later.
            let mut capi_func_type: __Cr_unique_ptr_3dab3<FuncType, destroyer> = {
                rt::temp!(t_3, __Cr_unique_ptr_3dab3<ValType, destroyer>);
                rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
                rt::temp!(t_4, __Cr_unique_ptr_3dab3<ValType, destroyer>);
                rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
                vec_unique_ptr_ValType_destroyer::make_unique_ptr_ValType_destroyer(t_1.p(), {
                    *t_3.p() = ValType::make(val_kind::I32);
                    t_3.live()
                });
                FuncType::make(t_1.live(), {
                    vec_unique_ptr_ValType_destroyer::make_unique_ptr_ValType_destroyer(t_2.p(), {
                        *t_4.p() = ValType::make(val_kind::I32);
                        t_4.live()
                    });
                    t_2.live()
                })
            };
            let _capi_func_type = rt::guard(&raw mut capi_func_type);
            let mut capi_func = Func::make_void_ptr(
                WasmCapiTest::store(this as *mut WasmCapiTest),
                capi_func_type.get(),
                Some(CapiFunction),
                base_summand as usize as *mut rt::c_void,
                None,
            );
            let _capi_func = rt::guard(&raw mut capi_func);
            let mut imports = rt::room!(vec<*mut Extern>);
            vec::<*mut Extern>::make_Func_ptr(&raw mut imports, capi_func.get());
            let _imports = rt::guard(&raw mut imports);
            __Cr_unique_ptr_3dab3::<Instance, destroyer>::op_assign_unique_ptr_Instance_destroyer_ref(
                &raw mut instance,
                &mut rt::scoped(Instance::make(
                    WasmCapiTest::store(this as *mut WasmCapiTest),
                    WasmCapiTest::module(this as *mut WasmCapiTest),
                    &raw const imports,
                    std::ptr::null_mut::<__Cr_unique_ptr_3dab3<Trap, destroyer>>(),
                ))
                .0,
            );
            // TODO(jkummerow): It may or may not be desirable to be able to set
            // host data even here and have it survive the import/export dance.
            // We are awaiting resolution of the discussion at:
            // https://github.com/WebAssembly/wasm-c-api/issues/100
        }
        {
            rt::local!(exports, vec_unique_ptr_Extern_destroyer);
            Instance::exports(exports, instance.op_arrow());
            let _exports = rt::guard(exports);
            let exported_func =
                Extern::func((*vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(exports, 0)).op_arrow());
            let kArg: i32 = 123;
            let mut args = rt::room!(vec<Val>);
            {
                rt::temp!(t_5, Val);
                Val::i32_(t_5.p(), kArg);
                vec::<Val>::make_Val(&raw mut args, t_5.live());
            }
            let _args = rt::guard(&raw mut args);
            let mut results = rt::room!(vec<Val>);
            vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, 1);
            let _results = rt::guard(&raw mut results);
            &mut rt::scoped(Func::call(exported_func, &raw const args, &raw mut results)).0
                as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"base_summand + kArg".as_ptr(),
                    c"results[0].i32()".as_ptr(),
                    &base_summand.wrapping_add(kArg),
                    &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_6, Message);
                        rt::temp!(t_8, AssertHelper);
                        Message::ctor(t_6.p());
                        let a_7 = t_6.live() as *const Message;
                        AssertHelper::ctor(
                            t_8.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            152,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_8.live(), a_7);
                    }
                }
            }
            // Host data should survive destruction of the own<> pointer.
            Ref::set_host_info(exported_func as *mut Ref, kHostData, None);
        }
        {
            rt::local!(exports, vec_unique_ptr_Extern_destroyer);
            Instance::exports(exports, instance.op_arrow());
            let _exports_2 = rt::guard(exports);
            let exported_func =
                Extern::func((*vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(exports, 0)).op_arrow());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_void_ptr_void_ptr(
                    &raw mut gtest_ar,
                    c"kHostData".as_ptr(),
                    c"exported_func->get_host_info()".as_ptr(),
                    &raw const kHostData,
                    &Ref::get_host_info(exported_func as *const Ref),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            159,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
        // Test that a Func can have its own internal metadata, an {env}, and
        // separate {host info}, without any of that interfering with each other.
        *g_host_data_finalized.p() = 0;
        *g_capi_function_finalized.p() = 0;
        base_summand = 23;
        let kFinalizerData: i32 = 345;
        {
            let mut capi_func_type: __Cr_unique_ptr_3dab3<FuncType, destroyer> = {
                rt::temp!(t_14, __Cr_unique_ptr_3dab3<ValType, destroyer>);
                rt::temp!(t_12, vec_unique_ptr_ValType_destroyer);
                rt::temp!(t_15, __Cr_unique_ptr_3dab3<ValType, destroyer>);
                rt::temp!(t_13, vec_unique_ptr_ValType_destroyer);
                vec_unique_ptr_ValType_destroyer::make_unique_ptr_ValType_destroyer(t_12.p(), {
                    *t_14.p() = ValType::make(val_kind::I32);
                    t_14.live()
                });
                FuncType::make(t_12.live(), {
                    vec_unique_ptr_ValType_destroyer::make_unique_ptr_ValType_destroyer(t_13.p(), {
                        *t_15.p() = ValType::make(val_kind::I32);
                        t_15.live()
                    });
                    t_13.live()
                })
            };
            let _capi_func_type_2 = rt::guard(&raw mut capi_func_type);
            let mut capi_func = Func::make_void_ptr(
                WasmCapiTest::store(this as *mut WasmCapiTest),
                capi_func_type.get(),
                Some(CapiFunction),
                base_summand as usize as *mut rt::c_void,
                Some(FinalizeCapiFunction),
            );
            let _capi_func_2 = rt::guard(&raw mut capi_func);
            Ref::set_host_info(
                capi_func.op_arrow() as *mut Ref,
                kFinalizerData as usize as *mut rt::c_void,
                Some(FinalizeHostData),
            );
            let kArg: i32 = 19;
            let mut args = rt::room!(vec<Val>);
            {
                rt::temp!(t_16, Val);
                Val::i32_(t_16.p(), kArg);
                vec::<Val>::make_Val(&raw mut args, t_16.live());
            }
            let _args_2 = rt::guard(&raw mut args);
            let mut results = rt::room!(vec<Val>);
            vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, 1);
            let _results_2 = rt::guard(&raw mut results);
            &mut rt::scoped(Func::call(capi_func.op_arrow(), &raw const args, &raw mut results)).0
                as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"base_summand + kArg".as_ptr(),
                    c"results[0].i32()".as_ptr(),
                    &base_summand.wrapping_add(kArg),
                    &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            181,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
        }
        __Cr_unique_ptr_3dab3::<Instance, destroyer>::reset_Instance_ptr(
            &raw mut instance,
            std::ptr::null_mut::<Instance>(),
        );
        WasmCapiTest::Shutdown(this as *mut WasmCapiTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"base_summand".as_ptr(),
                c"g_capi_function_finalized".as_ptr(),
                &raw const base_summand,
                g_capi_function_finalized.p(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kFinalizerData".as_ptr(),
                c"g_host_data_finalized".as_ptr(),
                &raw const kFinalizerData,
                g_host_data_finalized.p(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr =
            &raw const WasmCapiTest_CapiFunctionLifetimes_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_CapiFunctionLifetimes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_CapiFunctionLifetimes_Test_test_info_() {
    *WasmCapiTest_CapiFunctionLifetimes_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_7f51_07f51);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CapiFunctionLifetimes".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        122,
                    );
                    t_2.live()
                },
                GetTypeId_WasmCapiTest(),
                SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                    122,
                ),
                SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                    122,
                ),
                __Cr_unique_ptr_7f51_07f51::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_CapiFunctionLifetimes_Test>>(
                        TestFactoryImpl::<WasmCapiTest_CapiFunctionLifetimes_Test>::internal_new_86faf(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmCapiTest_CapiFunctionLifetimes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
