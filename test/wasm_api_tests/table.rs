// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/table.cc

use std::ptr;
use crate::lib::memory::{UniquePtrWasmCapiTestTableTest, allocator, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::value_type::{NO_SUPER_TYPE, ValueType, WASM_FUNC_REF, WASM_I32};
use crate::src::wasm::wasm_constants::EXTERNAL_TABLE;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{EXPR_CALL_INDIRECT, EXPR_I32_CONST, EXPR_LOCAL_GET};
use crate::test_::common::wasm::wasm_macro_gen::to_byte_module_type_index;
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptrrtcvoid, expect_eq_2, expect_eq_3,
    expect_eq_6, expect_false, expect_ne_6, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::wasm_api::wasm::{
    Extern, Func, Limits, Ref, Table, TableType, Trap, Val, ValKind, ValType, destroyer, vec,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn negate(args: Ptr<vec<Val>>, results: Ptr<vec<Val>>) -> unique_ptr<Trap, destroyer> {
    {
        rt::scoped!(Val, t = Val::with_i32(args.index(0).i32().wrapping_neg()));
        results.index_mut(0).assign_move(t.p());
    }
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn negate_plain(p0: *const vec<Val>, p1: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    negate(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn expect_trap(func: Ptr<Func>, arg1: i32, arg2: i32) {
    let mut args = rt::room!(vec<Val>);
    {
        rt::object!(t = Val::i32_with_i32(arg1));
        rt::object!(t_2 = Val::i32_with_i32(arg2));
        vec::make_with_2_args(args.p(), t, t_2);
    }
    let _args = rt::guard(args.p());
    rt::object!(mut results = vec::<Val>::make_uninitialized(1));
    rt::scoped!(unique_ptr<Trap, destroyer>, trap = func.call(args.p(), results.p()));
    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_ptrrtcvoid::<Trap>(c"nullptr".p(), c"trap".p(), Ptr::to(&mut Ptr::null()), trap.p()));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/wasm-api-tests/table.cc".p(),
                27,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn expect_result(expected: i32, func: Ptr<Func>, arg1: i32, arg2: i32) {
    let mut args = rt::room!(vec<Val>);
    {
        rt::object!(t = Val::i32_with_i32(arg1));
        rt::object!(t_2 = Val::i32_with_i32(arg2));
        vec::make_with_2_args(args.p(), t, t_2);
    }
    let _args = rt::guard(args.p());
    rt::object!(mut results = vec::<Val>::make_uninitialized(1));
    rt::scoped!(unique_ptr<Trap, destroyer>, trap = func.call(args.p(), results.p()));
    expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/table.cc", 34);
    expect_eq_2!(
        expected.p(),
        Ptr::to(&mut results.index_mut(0).i32()),
        i32,
        i32,
        c"expected",
        c"results[0].i32()",
        c"../../test/wasm-api-tests/table.cc",
        35
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestTableTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestTableTest, base: WasmCapiTest);

impl WasmCapiTestTableTest {
    pub unsafe fn test_body(&self) {
        let table_index =
            self.builder().add_table_with_max_size(WASM_FUNC_REF.to_value_type(), 2, 10, AddressType::I32);
        self.builder().add_export_import_export_kind_code(string_view::of(c"table"), EXTERNAL_TABLE, table_index);
        let sig_i_i_index = self.builder().add_signature(self.wasm_i_i_sig(), true, NO_SUPER_TYPE);
        let mut reps: [ValueType; 3] = [WASM_I32.to_value_type(), WASM_I32.to_value_type(), WASM_I32.to_value_type()];
        let mut call_sig = FunctionSig::new(1, 2, reps.p().cast());
        let mut call_code: [u8; 7] = [
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_CALL_INDIRECT as u8,
            to_byte_module_type_index(sig_i_i_index),
            0,
        ];
        self.add_exported_function(
            string_view::of(c"call_indirect"),
            call_code.p().cast(),
            rt::len(call_code.p()),
            call_sig.p(),
        );
        let mut f_code: [u8; 2] = [EXPR_LOCAL_GET as u8, 0];
        self.add_exported_function(string_view::of(c"f"), f_code.p().cast(), rt::len(f_code.p()), self.wasm_i_i_sig());
        let mut g_code: [u8; 2] = [EXPR_I32_CONST as u8, 42 & (1u8 << 7).wrapping_sub(1)];
        self.add_exported_function(string_view::of(c"g"), g_code.p().cast(), rt::len(g_code.p()), self.wasm_i_i_sig());
        // Set table[1] to {f}, which has function index 1.
        self.builder().set_indirect_function(table_index, 1, 1);
        rt::object!(mut imports = vec::<Ptr<Extern>>::make_uninitialized(0));
        self.instantiate(imports.p());
        let table = self.get_exported_table(0);
        let call_indirect = self.get_exported_function(1);
        let f = self.get_exported_function(2);
        let g = self.get_exported_function(3);
        rt::scoped!(unique_ptr<Func, destroyer>, h = Func::make(self.store(), self.cpp_i_i_sig(), Some(negate_plain)));
        // Try cloning.
        expect_true!(
            rt::scoped(table.copy()).0.same(table.cast()),
            c"../../test/wasm-api-tests/table.cc",
            c"table->copy()->same(table)",
            67
        );
        // Check initial table state.
        expect_eq_3!(
            Ptr::to(&mut 2),
            Ptr::to(&mut table.size()),
            c"2u",
            c"table->size()",
            c"../../test/wasm-api-tests/table.cc",
            70
        );
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(table.get(0)).0), unique_ptr<Ref, destroyer>, c"nullptr", c"table->get(0)", c"../../test/wasm-api-tests/table.cc", 71);
        expect_ne_6!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut rt::scoped(table.get(1)).0),
            Ref,
            c"table->get(1)",
            c"../../test/wasm-api-tests/table.cc",
            72
        );
        expect_trap(call_indirect, 0, 0);
        expect_result(7, call_indirect, 7, 1);
        expect_trap(call_indirect, 0, 2);
        // Mutate table.
        expect_true!(table.set(0, g.cast()), c"../../test/wasm-api-tests/table.cc", c"table->set(0, g)", 78);
        expect_true!(table.set(1, Ptr::null()), c"../../test/wasm-api-tests/table.cc", c"table->set(1, nullptr)", 79);
        expect_false!(table.set(2, f.cast()), c"../../test/wasm-api-tests/table.cc", c"table->set(2, f)", 80);
        expect_ne_6!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut rt::scoped(table.get(0)).0),
            Ref,
            c"table->get(0)",
            c"../../test/wasm-api-tests/table.cc",
            81
        );
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(table.get(1)).0), unique_ptr<Ref, destroyer>, c"nullptr", c"table->get(1)", c"../../test/wasm-api-tests/table.cc", 82);
        expect_result(42, call_indirect, 7, 0);
        expect_trap(call_indirect, 0, 1);
        expect_trap(call_indirect, 0, 2);
        // Grow table.
        expect_true!(table.grow(3, Ptr::null()), c"../../test/wasm-api-tests/table.cc", c"table->grow(3)", 88);
        expect_eq_3!(
            Ptr::to(&mut 5),
            Ptr::to(&mut table.size()),
            c"5u",
            c"table->size()",
            c"../../test/wasm-api-tests/table.cc",
            89
        );
        expect_true!(table.set(2, f.cast()), c"../../test/wasm-api-tests/table.cc", c"table->set(2, f)", 90);
        expect_true!(
            table.set(3, h.get().cast()),
            c"../../test/wasm-api-tests/table.cc",
            c"table->set(3, h.get())",
            91
        );
        expect_false!(table.set(5, Ptr::null()), c"../../test/wasm-api-tests/table.cc", c"table->set(5, nullptr)", 92);
        expect_ne_6!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut rt::scoped(table.get(2)).0),
            Ref,
            c"table->get(2)",
            c"../../test/wasm-api-tests/table.cc",
            93
        );
        expect_ne_6!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut rt::scoped(table.get(3)).0),
            Ref,
            c"table->get(3)",
            c"../../test/wasm-api-tests/table.cc",
            94
        );
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(table.get(4)).0), unique_ptr<Ref, destroyer>, c"nullptr", c"table->get(4)", c"../../test/wasm-api-tests/table.cc", 95);
        expect_result(5, call_indirect, 5, 2);
        expect_result(-6, call_indirect, 6, 3);
        expect_trap(call_indirect, 0, 4);
        expect_trap(call_indirect, 0, 5);
        expect_true!(table.grow(2, f.cast()), c"../../test/wasm-api-tests/table.cc", c"table->grow(2, f)", 100);
        expect_eq_3!(
            Ptr::to(&mut 7),
            Ptr::to(&mut table.size()),
            c"7u",
            c"table->size()",
            c"../../test/wasm-api-tests/table.cc",
            101
        );
        expect_ne_6!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut rt::scoped(table.get(5)).0),
            Ref,
            c"table->get(5)",
            c"../../test/wasm-api-tests/table.cc",
            102
        );
        expect_ne_6!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut rt::scoped(table.get(6)).0),
            Ref,
            c"table->get(6)",
            c"../../test/wasm-api-tests/table.cc",
            103
        );
        expect_false!(table.grow(5, Ptr::null()), c"../../test/wasm-api-tests/table.cc", c"table->grow(5)", 104);
        expect_true!(table.grow(3, Ptr::null()), c"../../test/wasm-api-tests/table.cc", c"table->grow(3)", 105);
        expect_true!(table.grow(0, Ptr::null()), c"../../test/wasm-api-tests/table.cc", c"table->grow(0)", 106);
        // Create standalone table.
        // TODO(wasm+): Once Wasm allows multiple tables, turn this into import.
        rt::scoped!(unique_ptr<TableType, destroyer>, tabletype = TableType::make(Ptr::to(&mut rt::scoped(ValType::make(ValKind::FUNCREF)).0), Limits::new(5, 5)));
        rt::scoped!(unique_ptr<Table, destroyer>, table2 = Table::make(self.store(), tabletype.get(), Ptr::null()));
        expect_eq_3!(
            Ptr::to(&mut 5),
            Ptr::to(&mut table2.size()),
            c"5u",
            c"table2->size()",
            c"../../test/wasm-api-tests/table.cc",
            113
        );
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(table2.arrow().get(0)).0), unique_ptr<Ref, destroyer>, c"nullptr", c"table2->get(0)", c"../../test/wasm-api-tests/table.cc", 114);
        expect_false!(table2.grow(1, Ptr::null()), c"../../test/wasm-api-tests/table.cc", c"table2->grow(1)", 115);
        expect_true!(table2.grow(0, Ptr::null()), c"../../test/wasm-api-tests/table.cc", c"table2->grow(0)", 116);
        rt::scoped!(unique_ptr<Table, destroyer>, table3 = Table::make(self.store(), tabletype.get(), f.cast()));
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_ptrrtcvoid::<Ref>(c"nullptr".p(), c"table3->get(0)".p(), Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(table3.arrow().get(0)).0)));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/wasm-api-tests/table.cc".p(),
                            119,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        expect_true_2!(
            f.same(rt::scoped(table3.arrow().get(0)).0.get()),
            c"../../test/wasm-api-tests/table.cc",
            c"f->same(table3->get(0).get())",
            120
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Table".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/table.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    40,
                ))
                .0,
            ),
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/table.cc".p(), 40),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/table.cc".p(),
                40,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestTableTest>(TestFactoryImpl::<
                    WasmCapiTestTableTest,
                >::new_wasm_capi_test_table_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiTestTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestTableTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestTableTest),
    pub delete: unsafe fn(*mut WasmCapiTestTableTest),
    pub set_up: unsafe fn(*mut WasmCapiTestTableTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestTableTest),
    pub test_body: unsafe fn(*mut WasmCapiTestTableTest),
    pub setup: unsafe fn(*mut WasmCapiTestTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_TABLE_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestTableTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmCapiTestTableTestVtable {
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
