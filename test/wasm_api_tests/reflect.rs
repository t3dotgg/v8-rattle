// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/reflect.cc

use std::ptr;
use crate::imports::strncmp;
use crate::lib::memory::{UniquePtrWasmCapiTestReflectTest, allocator, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::unreachable;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::value_type::{ValueType, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_FUNC_REF, WASM_I32, WASM_I64};
use crate::src::wasm::wasm_constants::{EXTERNAL_MEMORY, EXTERNAL_TABLE};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::EXPR_UNREACHABLE;
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::wasm_api::wasm::{ExportType, Extern, ExternKind, Mutability, Name, ValKind, destroyer, vec};
use rt::{Place as _, Ptr, Text as _};

pub static FUNC_NAME: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"func1".as_ptr()));

pub static GLOBAL_NAME: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"global2".as_ptr()));

pub static TABLE_NAME: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"table3".as_ptr()));

pub static MEMORY_NAME: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"memory4".as_ptr()));

pub unsafe fn expect_name(expected: Ptr<i8>, name: Ptr<Name>) {
    let len: usize = rt::strlen(expected);
    expect_eq!(
        len.p(),
        Ptr::to(&mut name.size()),
        usize,
        usize,
        c"len",
        c"name.size()",
        c"../../test/wasm-api-tests/reflect.cc",
        30
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut strncmp(expected.raw(), name.get().raw(), len)),
        i32,
        i32,
        c"0",
        c"strncmp(expected, name.get(), len)",
        c"../../test/wasm-api-tests/reflect.cc",
        31
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestReflectTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestReflectTest, base: WasmCapiTest);

impl WasmCapiTestReflectTest {
    pub unsafe fn test_body(&self) {
        // Create a module exporting a function, a global, a table, and a memory.
        let mut code: [u8; 1] = [EXPR_UNREACHABLE as u8];
        let mut types: [ValueType; 6] = [
            WASM_I32.to_value_type(),
            WASM_EXTERN_REF.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
        ];
        let mut sig = FunctionSig::new(2, 4, types.p().cast());
        self.add_exported_function(
            string_view::from_value(*FUNC_NAME.p()),
            code.p().cast(),
            rt::len(code.p()),
            sig.p(),
        );
        self.builder().add_exported_global(
            WASM_F64.to_value_type(),
            false,
            WasmInitExpr::from_f64(0.0),
            string_view::from_value(*GLOBAL_NAME.p()),
        );
        self.builder().add_table_with_max_size(WASM_FUNC_REF.to_value_type(), 12, 12, AddressType::I32);
        self.builder().add_export_import_export_kind_code(string_view::from_value(*TABLE_NAME.p()), EXTERNAL_TABLE, 0);
        self.builder().add_memory(1);
        self.builder().add_export_import_export_kind_code(
            string_view::from_value(*MEMORY_NAME.p()),
            EXTERNAL_MEMORY,
            0,
        );
        rt::object!(mut imports = vec::<Ptr<Extern>>::make_uninitialized(0));
        self.instantiate(imports.p());
        rt::object!(vec<unique_ptr<ExportType, destroyer>>, export_types = self.module().exports());
        let exports = self.exports();
        expect_eq!(
            Ptr::to(&mut exports.size()),
            Ptr::to(&mut export_types.size()),
            usize,
            usize,
            c"exports.size()",
            c"export_types.size()",
            c"../../test/wasm-api-tests/reflect.cc",
            57
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut exports.size()),
            u32,
            usize,
            c"4u",
            c"exports.size()",
            c"../../test/wasm-api-tests/reflect.cc",
            58
        );
        let mut i: usize = 0;
        while i < exports.size() {
            let kind = exports.index(i).kind();
            let extern_type = export_types.index_mut(i).type_();
            expect_eq!(
                kind.p(),
                Ptr::to(&mut extern_type.kind()),
                ExternKind,
                ExternKind,
                c"kind",
                c"extern_type->kind()",
                c"../../test/wasm-api-tests/reflect.cc",
                62
            );
            if matches!(kind, ExternKind::FUNC) {
                expect_name(*FUNC_NAME.p(), export_types.index_mut(i).name());
                let type_ = extern_type.func();
                let params = type_.params();
                expect_eq!(
                    Ptr::to(&mut 4),
                    Ptr::to(&mut params.size()),
                    u32,
                    usize,
                    c"4u",
                    c"params.size()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    67
                );
                expect_eq!(
                    Ptr::to(&mut ValKind::I32),
                    Ptr::to(&mut params.index(0).kind()),
                    ValKind,
                    ValKind,
                    c"::wasm::ValKind::I32",
                    c"params[0]->kind()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    68
                );
                expect_eq!(
                    Ptr::to(&mut ValKind::I64),
                    Ptr::to(&mut params.index(1).kind()),
                    ValKind,
                    ValKind,
                    c"::wasm::ValKind::I64",
                    c"params[1]->kind()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    69
                );
                expect_eq!(
                    Ptr::to(&mut ValKind::F32),
                    Ptr::to(&mut params.index(2).kind()),
                    ValKind,
                    ValKind,
                    c"::wasm::ValKind::F32",
                    c"params[2]->kind()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    70
                );
                expect_eq!(
                    Ptr::to(&mut ValKind::F64),
                    Ptr::to(&mut params.index(3).kind()),
                    ValKind,
                    ValKind,
                    c"::wasm::ValKind::F64",
                    c"params[3]->kind()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    71
                );
                let results = type_.results();
                expect_eq!(
                    Ptr::to(&mut 2),
                    Ptr::to(&mut results.size()),
                    u32,
                    usize,
                    c"2u",
                    c"results.size()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    73
                );
                expect_eq!(
                    Ptr::to(&mut ValKind::I32),
                    Ptr::to(&mut results.index(0).kind()),
                    ValKind,
                    ValKind,
                    c"::wasm::ValKind::I32",
                    c"results[0]->kind()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    74
                );
                expect_eq!(
                    Ptr::to(&mut ValKind::EXTERNREF),
                    Ptr::to(&mut results.index(1).kind()),
                    ValKind,
                    ValKind,
                    c"::wasm::ValKind::EXTERNREF",
                    c"results[1]->kind()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    75
                );
                let func = exports.index(i).func_mut();
                expect_eq!(
                    Ptr::to(&mut 4),
                    Ptr::to(&mut func.param_arity()),
                    u32,
                    usize,
                    c"4u",
                    c"func->param_arity()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    78
                );
                expect_eq_2!(
                    Ptr::to(&mut 2),
                    Ptr::to(&mut func.result_arity()),
                    u32,
                    usize,
                    c"2u",
                    c"func->result_arity()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    79
                );
            } else if matches!(kind, ExternKind::GLOBAL) {
                expect_name(*GLOBAL_NAME.p(), export_types.index_mut(i).name());
                let type_ = extern_type.global();
                expect_eq!(
                    Ptr::to(&mut ValKind::F64),
                    Ptr::to(&mut type_.content().kind()),
                    ValKind,
                    ValKind,
                    c"::wasm::ValKind::F64",
                    c"type->content()->kind()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    84
                );
                expect_eq_2!(
                    Ptr::to(&mut Mutability::CONST),
                    Ptr::to(&mut type_.mutability()),
                    Mutability,
                    Mutability,
                    c"::wasm::Mutability::CONST",
                    c"type->mutability()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    85
                );
            } else if matches!(kind, ExternKind::TABLE) {
                expect_name(*TABLE_NAME.p(), export_types.index_mut(i).name());
                let type_ = extern_type.table();
                expect_eq!(
                    Ptr::to(&mut ValKind::FUNCREF),
                    Ptr::to(&mut type_.element().kind()),
                    ValKind,
                    ValKind,
                    c"::wasm::ValKind::FUNCREF",
                    c"type->element()->kind()",
                    c"../../test/wasm-api-tests/reflect.cc",
                    90
                );
                let limits = *type_.limits();
                expect_eq_3!(
                    Ptr::to(&mut 12),
                    limits.min.p(),
                    c"12u",
                    c"limits.min",
                    c"../../test/wasm-api-tests/reflect.cc",
                    92
                );
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"12u".p(), c"limits.max".p(), Ptr::to(&mut 12), limits.max.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/wasm-api-tests/reflect.cc".p(),
                            93,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            } else if matches!(kind, ExternKind::MEMORY) {
                expect_name(*MEMORY_NAME.p(), export_types.index_mut(i).name());
                let type_ = extern_type.memory();
                let limits = *type_.limits();
                expect_eq_3!(
                    Ptr::to(&mut 1),
                    limits.min.p(),
                    c"1u",
                    c"limits.min",
                    c"../../test/wasm-api-tests/reflect.cc",
                    99
                );
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"std::numeric_limits<uint32_t>::max()".p(), c"limits.max".p(), Ptr::to(&mut u32::MAX), limits.max.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/wasm-api-tests/reflect.cc".p(),
                            100,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            } else {
                unreachable!();
            }
            i += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Reflect".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/reflect.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    36,
                ))
                .0,
            ),
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/reflect.cc".p(), 36),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/reflect.cc".p(),
                36,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestReflectTest>(TestFactoryImpl::<
                    WasmCapiTestReflectTest,
                >::new_wasm_capi_test_reflect_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiTestReflectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_REFLECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestReflectTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestReflectTest),
    pub delete: unsafe fn(*mut WasmCapiTestReflectTest),
    pub set_up: unsafe fn(*mut WasmCapiTestReflectTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestReflectTest),
    pub test_body: unsafe fn(*mut WasmCapiTestReflectTest),
    pub setup: unsafe fn(*mut WasmCapiTestReflectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_REFLECT_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestReflectTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmCapiTestReflectTestVtable {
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
