// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/globals.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, make_unique_T_712, unique_ptr_e818};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::{ValueType, kWasmF32, kWasmI64};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, wasm_module_builder_import_encoding};
use crate::src::wasm::wasm_opcodes::{kExprGlobalGet, kExprGlobalSet, kExprLocalGet};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCapiTest;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
use crate::third_party::wasm_api::wasm::{
    Extern, Func, Global, GlobalType, Ref, Trap, Val, ValType, destroyer, mutability, val_kind, vec,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Globals_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Globals_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_Globals_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_Globals_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_Globals_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_Globals_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_Globals_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_Globals_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_Globals_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_Globals_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTest_Globals_Test_vtable {
            destroy: WasmCapiTest_Globals_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiTest_Globals_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiTest_Globals_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiTest_Globals_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let kMutable = true;
        let kImmutable = false;
        // Define imported and exported globals in the module.
        let cfi_index = WasmModuleBuilder::AddGlobalImport(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"const f32".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            kWasmF32.to_ValueType(),
            kImmutable,
            basic_string_view::<i8, char_traits_i8>::new(),
            wasm_module_builder_import_encoding::kRegular,
        );
        let cii_index = WasmModuleBuilder::AddGlobalImport(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"const i64".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            kWasmI64.to_ValueType(),
            kImmutable,
            basic_string_view::<i8, char_traits_i8>::new(),
            wasm_module_builder_import_encoding::kRegular,
        );
        let vfi_index = WasmModuleBuilder::AddGlobalImport(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"var f32".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            kWasmF32.to_ValueType(),
            kMutable,
            basic_string_view::<i8, char_traits_i8>::new(),
            wasm_module_builder_import_encoding::kRegular,
        );
        let vii_index = WasmModuleBuilder::AddGlobalImport(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"var i64".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            kWasmI64.to_ValueType(),
            kMutable,
            basic_string_view::<i8, char_traits_i8>::new(),
            wasm_module_builder_import_encoding::kRegular,
        );
        let kNumImported: i32 = 4;
        let cfe_index = (kNumImported as u32).wrapping_add(WasmModuleBuilder::AddExportedGlobal(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            kWasmF32.to_ValueType(),
            kImmutable,
            WasmInitExpr::new(5.0),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"const f32".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ));
        let cie_index = (kNumImported as u32).wrapping_add(WasmModuleBuilder::AddExportedGlobal(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            kWasmI64.to_ValueType(),
            kImmutable,
            WasmInitExpr::new_isize(6),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"const i64".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ));
        let vfe_index = (kNumImported as u32).wrapping_add(WasmModuleBuilder::AddExportedGlobal(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            kWasmF32.to_ValueType(),
            kMutable,
            WasmInitExpr::new(7.0),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"var f32".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ));
        let vie_index = (kNumImported as u32).wrapping_add(WasmModuleBuilder::AddExportedGlobal(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            kWasmI64.to_ValueType(),
            kMutable,
            WasmInitExpr::new_isize(8),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"var i64".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ));
        // Define functions for inspecting globals.
        let mut f32_type: [ValueType; 1] = [kWasmF32.to_ValueType()];
        let mut i64_type: [ValueType; 1] = [kWasmI64.to_ValueType()];
        let mut return_f32 = Signature::<ValueType>::new(1, 0, &raw mut f32_type as *const ValueType);
        let mut return_i64 = Signature::<ValueType>::new(1, 0, &raw mut i64_type as *const ValueType);
        let mut gcfi: [u8; 2] = [kExprGlobalGet as u8, cfi_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get const f32 import".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
            &raw mut gcfi as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_f32,
        );
        let mut gcii: [u8; 2] = [kExprGlobalGet as u8, cii_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get const i64 import".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
            &raw mut gcii as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_i64,
        );
        let mut gvfi: [u8; 2] = [kExprGlobalGet as u8, vfi_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get var f32 import".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut gvfi as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_f32,
        );
        let mut gvii: [u8; 2] = [kExprGlobalGet as u8, vii_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get var i64 import".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut gvii as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_i64,
        );
        let mut gcfe: [u8; 2] = [kExprGlobalGet as u8, cfe_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get const f32 export".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
            &raw mut gcfe as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_f32,
        );
        let mut gcie: [u8; 2] = [kExprGlobalGet as u8, cie_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get const i64 export".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
            &raw mut gcie as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_i64,
        );
        let mut gvfe: [u8; 2] = [kExprGlobalGet as u8, vfe_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get var f32 export".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut gvfe as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_f32,
        );
        let mut gvie: [u8; 2] = [kExprGlobalGet as u8, vie_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get var i64 export".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut gvie as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_i64,
        );
        // Define functions for manipulating globals.
        let mut param_f32 = Signature::<ValueType>::new(0, 1, &raw mut f32_type as *const ValueType);
        let mut param_i64 = Signature::<ValueType>::new(0, 1, &raw mut i64_type as *const ValueType);
        let mut svfi: [u8; 4] = [kExprLocalGet as u8, 0, kExprGlobalSet as u8, vfi_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"set var f32 import".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut svfi as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut param_f32,
        );
        let mut svii: [u8; 4] = [kExprLocalGet as u8, 0, kExprGlobalSet as u8, vii_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"set var i64 import".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut svii as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut param_i64,
        );
        let mut svfe: [u8; 4] = [kExprLocalGet as u8, 0, kExprGlobalSet as u8, vfe_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"set var f32 export".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut svfe as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut param_f32,
        );
        let mut svie: [u8; 4] = [kExprLocalGet as u8, 0, kExprGlobalSet as u8, vie_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"set var i64 export".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut svie as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut param_i64,
        );
        // Create imported globals.
        let mut const_f32_type = GlobalType::make(&mut rt::scoped(ValType::make(val_kind::F32)).0, mutability::CONST);
        let _const_f32_type = rt::guard(&raw mut const_f32_type);
        let mut const_i64_type = GlobalType::make(&mut rt::scoped(ValType::make(val_kind::I64)).0, mutability::CONST);
        let _const_i64_type = rt::guard(&raw mut const_i64_type);
        let mut var_f32_type = GlobalType::make(&mut rt::scoped(ValType::make(val_kind::F32)).0, mutability::VAR);
        let _var_f32_type = rt::guard(&raw mut var_f32_type);
        let mut var_i64_type = GlobalType::make(&mut rt::scoped(ValType::make(val_kind::I64)).0, mutability::VAR);
        let _var_i64_type = rt::guard(&raw mut var_i64_type);
        let mut const_f32_import: __Cr_unique_ptr_3dab3<Global, destroyer> = {
            rt::temp!(t_1, Val);
            Global::make(WasmCapiTest::store(this as *mut WasmCapiTest), const_f32_type.get(), {
                Val::f32_(t_1.p(), 1.0);
                t_1.live()
            })
        };
        let _const_f32_import = rt::guard(&raw mut const_f32_import);
        let mut const_i64_import: __Cr_unique_ptr_3dab3<Global, destroyer> = {
            rt::temp!(t_2, Val);
            Global::make(WasmCapiTest::store(this as *mut WasmCapiTest), const_i64_type.get(), {
                Val::i64__isize(t_2.p(), 2);
                t_2.live()
            })
        };
        let _const_i64_import = rt::guard(&raw mut const_i64_import);
        let mut var_f32_import: __Cr_unique_ptr_3dab3<Global, destroyer> = {
            rt::temp!(t_3, Val);
            Global::make(WasmCapiTest::store(this as *mut WasmCapiTest), var_f32_type.get(), {
                Val::f32_(t_3.p(), 3.0);
                t_3.live()
            })
        };
        let _var_f32_import = rt::guard(&raw mut var_f32_import);
        let mut var_i64_import: __Cr_unique_ptr_3dab3<Global, destroyer> = {
            rt::temp!(t_4, Val);
            Global::make(WasmCapiTest::store(this as *mut WasmCapiTest), var_i64_type.get(), {
                Val::i64__isize(t_4.p(), 4);
                t_4.live()
            })
        };
        let _var_i64_import = rt::guard(&raw mut var_i64_import);
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_Global_ptr_0389(
            &raw mut imports,
            const_f32_import.get(),
            const_i64_import.get(),
            var_f32_import.get(),
            var_i64_import.get(),
        );
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        // Extract exports.
        let mut i: usize = 0;
        let const_f32_export = WasmCapiTest::GetExportedGlobal(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let const_i64_export = WasmCapiTest::GetExportedGlobal(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let var_f32_export = WasmCapiTest::GetExportedGlobal(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let var_i64_export = WasmCapiTest::GetExportedGlobal(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_const_f32_import = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_const_i64_import = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_var_f32_import = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_var_i64_import = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_const_f32_export = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_const_i64_export = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_var_f32_export = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_var_i64_export = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let set_var_f32_import = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let set_var_i64_import = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let set_var_f32_export = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let set_var_i64_export = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        // Try cloning.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Global::copy(var_f32_import.op_arrow())).0.op_arrow() as *const Ref,
                    var_f32_import.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"var_f32_import->copy()->same(var_f32_import.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // Check initial values.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Val);
                EqHelper::Compare_f32_f32(
                    &raw mut gtest_ar,
                    c"1.f".as_ptr(),
                    c"const_f32_import->get().f32()".as_ptr(),
                    &1.0,
                    &Val::f32__const({
                        Global::get(t_9.p(), const_f32_import.op_arrow());
                        t_9.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_13, Val);
                EqHelper::Compare_i32_isize(
                    &raw mut gtest_ar,
                    c"2".as_ptr(),
                    c"const_i64_import->get().i64()".as_ptr(),
                    &2,
                    &Val::i64_({
                        Global::get(t_13.p(), const_i64_import.op_arrow());
                        t_13.live()
                    }),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_17, Val);
                EqHelper::Compare_f32_f32(
                    &raw mut gtest_ar,
                    c"3.f".as_ptr(),
                    c"var_f32_import->get().f32()".as_ptr(),
                    &3.0,
                    &Val::f32__const({
                        Global::get(t_17.p(), var_f32_import.op_arrow());
                        t_17.live()
                    }),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_21, Val);
                EqHelper::Compare_i32_isize(
                    &raw mut gtest_ar,
                    c"4".as_ptr(),
                    c"var_i64_import->get().i64()".as_ptr(),
                    &4,
                    &Val::i64_({
                        Global::get(t_21.p(), var_i64_import.op_arrow());
                        t_21.live()
                    }),
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_25, Val);
                EqHelper::Compare_f32_f32(
                    &raw mut gtest_ar,
                    c"5.f".as_ptr(),
                    c"const_f32_export->get().f32()".as_ptr(),
                    &5.0,
                    &Val::f32__const({
                        Global::get(t_25.p(), const_f32_export);
                        t_25.live()
                    }),
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, Val);
                EqHelper::Compare_i32_isize(
                    &raw mut gtest_ar,
                    c"6".as_ptr(),
                    c"const_i64_export->get().i64()".as_ptr(),
                    &6,
                    &Val::i64_({
                        Global::get(t_29.p(), const_i64_export);
                        t_29.live()
                    }),
                );
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_33, Val);
                EqHelper::Compare_f32_f32(
                    &raw mut gtest_ar,
                    c"7.f".as_ptr(),
                    c"var_f32_export->get().f32()".as_ptr(),
                    &7.0,
                    &Val::f32__const({
                        Global::get(t_33.p(), var_f32_export);
                        t_33.live()
                    }),
                );
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_37, Val);
                EqHelper::Compare_i32_isize(
                    &raw mut gtest_ar,
                    c"8".as_ptr(),
                    c"var_i64_export->get().i64()".as_ptr(),
                    &8,
                    &Val::i64_({
                        Global::get(t_37.p(), var_i64_export);
                        t_37.live()
                    }),
                );
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        let mut result = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut result, 1);
        let _result = rt::guard(&raw mut result);
        let mut empty_args = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut empty_args, 0);
        let _empty_args = rt::guard(&raw mut empty_args);
        &mut rt::scoped(Func::call(get_const_f32_import, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"1.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &1.0,
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        &mut rt::scoped(Func::call(get_const_i64_import, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &2,
                &Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_f32_import, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"3.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &3.0,
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_i64_import, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &4,
                &Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        &mut rt::scoped(Func::call(get_const_f32_export, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"5.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &5.0,
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        &mut rt::scoped(Func::call(get_const_i64_export, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &6,
                &Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_56, Message);
                    rt::temp!(t_58, AssertHelper);
                    Message::ctor(t_56.p());
                    let a_57 = t_56.live() as *const Message;
                    AssertHelper::ctor(
                        t_58.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_58.live(), a_57);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_f32_export, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"7.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &7.0,
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_59, Message);
                    rt::temp!(t_61, AssertHelper);
                    Message::ctor(t_59.p());
                    let a_60 = t_59.live() as *const Message;
                    AssertHelper::ctor(
                        t_61.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_61.live(), a_60);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_i64_export, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &8,
                &Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor(
                        t_64.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
            }
        }
        // Modify variables through the API and check again.
        {
            rt::temp!(t_65, Val);
            Global::set(var_f32_import.op_arrow(), {
                Val::f32_(t_65.p(), 33.0);
                t_65.live()
            });
        }
        {
            rt::temp!(t_66, Val);
            Global::set(var_i64_import.op_arrow(), {
                Val::i64__isize(t_66.p(), 34);
                t_66.live()
            });
        }
        {
            rt::temp!(t_67, Val);
            Val::f32_(t_67.p(), 35.0);
            Global::set(var_f32_export, t_67.live());
        }
        {
            rt::temp!(t_68, Val);
            Val::i64__isize(t_68.p(), 36);
            Global::set(var_i64_export, t_68.live());
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_69, Val);
                EqHelper::Compare_f32_f32(
                    &raw mut gtest_ar,
                    c"33.f".as_ptr(),
                    c"var_f32_import->get().f32()".as_ptr(),
                    &33.0,
                    &Val::f32__const({
                        Global::get(t_69.p(), var_f32_import.op_arrow());
                        t_69.live()
                    }),
                );
            }
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_73, Val);
                EqHelper::Compare_i32_isize(
                    &raw mut gtest_ar,
                    c"34".as_ptr(),
                    c"var_i64_import->get().i64()".as_ptr(),
                    &34,
                    &Val::i64_({
                        Global::get(t_73.p(), var_i64_import.op_arrow());
                        t_73.live()
                    }),
                );
            }
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_74, Message);
                    rt::temp!(t_76, AssertHelper);
                    Message::ctor(t_74.p());
                    let a_75 = t_74.live() as *const Message;
                    AssertHelper::ctor(
                        t_76.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_76.live(), a_75);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_77, Val);
                EqHelper::Compare_f32_f32(
                    &raw mut gtest_ar,
                    c"35.f".as_ptr(),
                    c"var_f32_export->get().f32()".as_ptr(),
                    &35.0,
                    &Val::f32__const({
                        Global::get(t_77.p(), var_f32_export);
                        t_77.live()
                    }),
                );
            }
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_81, Val);
                EqHelper::Compare_i32_isize(
                    &raw mut gtest_ar,
                    c"36".as_ptr(),
                    c"var_i64_export->get().i64()".as_ptr(),
                    &36,
                    &Val::i64_({
                        Global::get(t_81.p(), var_i64_export);
                        t_81.live()
                    }),
                );
            }
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_f32_import, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"33.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &33.0,
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_i64_import, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &34,
                &Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_88, Message);
                    rt::temp!(t_90, AssertHelper);
                    Message::ctor(t_88.p());
                    let a_89 = t_88.live() as *const Message;
                    AssertHelper::ctor(
                        t_90.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_90.live(), a_89);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_f32_export, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"35.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &35.0,
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_91, Message);
                    rt::temp!(t_93, AssertHelper);
                    Message::ctor(t_91.p());
                    let a_92 = t_91.live() as *const Message;
                    AssertHelper::ctor(
                        t_93.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_93.live(), a_92);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_i64_export, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"36".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &36,
                &Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_94, Message);
                    rt::temp!(t_96, AssertHelper);
                    Message::ctor(t_94.p());
                    let a_95 = t_94.live() as *const Message;
                    AssertHelper::ctor(
                        t_96.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_96.live(), a_95);
                }
            }
        }
        // Modify variables through calls and check again.
        let mut empty_rets = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut empty_rets, 0);
        let _empty_rets = rt::guard(&raw mut empty_rets);
        let mut args = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut args, 1);
        let _args = rt::guard(&raw mut args);
        {
            rt::temp!(t_97, Val);
            Val::f32_(t_97.p(), 73.0);
            let a_98 = t_97.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_98);
        }
        &mut rt::scoped(Func::call(set_var_f32_import, &raw const args, &raw mut empty_rets)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            rt::temp!(t_99, Val);
            Val::i64__isize(t_99.p(), 74);
            let a_100 = t_99.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_100);
        }
        &mut rt::scoped(Func::call(set_var_i64_import, &raw const args, &raw mut empty_rets)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            rt::temp!(t_101, Val);
            Val::f32_(t_101.p(), 75.0);
            let a_102 = t_101.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_102);
        }
        &mut rt::scoped(Func::call(set_var_f32_export, &raw const args, &raw mut empty_rets)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            rt::temp!(t_103, Val);
            Val::i64__isize(t_103.p(), 76);
            let a_104 = t_103.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_104);
        }
        &mut rt::scoped(Func::call(set_var_i64_export, &raw const args, &raw mut empty_rets)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_105, Val);
                EqHelper::Compare_f32_f32(
                    &raw mut gtest_ar,
                    c"73.f".as_ptr(),
                    c"var_f32_import->get().f32()".as_ptr(),
                    &73.0,
                    &Val::f32__const({
                        Global::get(t_105.p(), var_f32_import.op_arrow());
                        t_105.live()
                    }),
                );
            }
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = t_106.live() as *const Message;
                    AssertHelper::ctor(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_109, Val);
                EqHelper::Compare_i32_isize(
                    &raw mut gtest_ar,
                    c"74".as_ptr(),
                    c"var_i64_import->get().i64()".as_ptr(),
                    &74,
                    &Val::i64_({
                        Global::get(t_109.p(), var_i64_import.op_arrow());
                        t_109.live()
                    }),
                );
            }
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = t_110.live() as *const Message;
                    AssertHelper::ctor(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_113, Val);
                EqHelper::Compare_f32_f32(
                    &raw mut gtest_ar,
                    c"75.f".as_ptr(),
                    c"var_f32_export->get().f32()".as_ptr(),
                    &75.0,
                    &Val::f32__const({
                        Global::get(t_113.p(), var_f32_export);
                        t_113.live()
                    }),
                );
            }
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_114, Message);
                    rt::temp!(t_116, AssertHelper);
                    Message::ctor(t_114.p());
                    let a_115 = t_114.live() as *const Message;
                    AssertHelper::ctor(
                        t_116.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_116.live(), a_115);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_117, Val);
                EqHelper::Compare_i32_isize(
                    &raw mut gtest_ar,
                    c"76".as_ptr(),
                    c"var_i64_export->get().i64()".as_ptr(),
                    &76,
                    &Val::i64_({
                        Global::get(t_117.p(), var_i64_export);
                        t_117.live()
                    }),
                );
            }
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_118, Message);
                    rt::temp!(t_120, AssertHelper);
                    Message::ctor(t_118.p());
                    let a_119 = t_118.live() as *const Message;
                    AssertHelper::ctor(
                        t_120.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_120.live(), a_119);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_f32_import, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"73.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &73.0,
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_121, Message);
                    rt::temp!(t_123, AssertHelper);
                    Message::ctor(t_121.p());
                    let a_122 = t_121.live() as *const Message;
                    AssertHelper::ctor(
                        t_123.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_123.live(), a_122);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_i64_import, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"74".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &74,
                &Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_124, Message);
                    rt::temp!(t_126, AssertHelper);
                    Message::ctor(t_124.p());
                    let a_125 = t_124.live() as *const Message;
                    AssertHelper::ctor(
                        t_126.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_126.live(), a_125);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_f32_export, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"75.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &75.0,
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_31 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_127, Message);
                    rt::temp!(t_129, AssertHelper);
                    Message::ctor(t_127.p());
                    let a_128 = t_127.live() as *const Message;
                    AssertHelper::ctor(
                        t_129.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_129.live(), a_128);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_i64_export, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"76".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &76,
                &Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_32 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_130, Message);
                    rt::temp!(t_132, AssertHelper);
                    Message::ctor(t_130.p());
                    let a_131 = t_130.live() as *const Message;
                    AssertHelper::ctor(
                        t_132.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_132.live(), a_131);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_Globals_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_Globals_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_Globals_Test_test_info_() {
    *WasmCapiTest_Globals_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e818);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Globals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    13,
                );
                t_2.live()
            },
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                13,
            ),
            unique_ptr_e818::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_Globals_Test>>(TestFactoryImpl::<
                    WasmCapiTest_Globals_Test,
                >::internal_new_c7098(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_Globals_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
