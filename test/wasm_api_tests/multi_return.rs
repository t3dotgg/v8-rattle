// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/multi-return.cc

use std::ptr;
use crate::lib::memory::{UniquePtrWasmCapiTestMultiReturnTest, allocator, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::value_type::{ValueType, WASM_I32, WASM_I64};
use crate::src::wasm::wasm_module_builder::ImportEncoding;
use crate::src::wasm::wasm_opcodes::{EXPR_CALL_FUNCTION, EXPR_LOCAL_GET};
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_6,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::wasm_api::wasm::{Extern, Func, FuncType, Trap, Val, ValKind, ValType, destroyer, vec};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn callback(args: Ptr<vec<Val>>, results: Ptr<vec<Val>>) -> unique_ptr<Trap, destroyer> {
    {
        rt::object!(Val, t = args.index(3).copy());
        results.index_mut(0).assign_move(t);
    }
    {
        rt::object!(Val, t = args.index(1).copy());
        results.index_mut(1).assign_move(t);
    }
    {
        rt::object!(Val, t = args.index(2).copy());
        results.index_mut(2).assign_move(t);
    }
    {
        rt::object!(Val, t = args.index(0).copy());
        results.index_mut(3).assign_move(t);
    }
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn callback_plain(p0: *const vec<Val>, p1: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    callback(Ptr::new(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestMultiReturnTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestMultiReturnTest, base: WasmCapiTest);

impl WasmCapiTestMultiReturnTest {
    pub unsafe fn test_body(&self) {
        let mut reps: [ValueType; 8] = [
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_I32.to_value_type(),
        ];
        let mut sig = FunctionSig::new(4, 4, reps.p().cast());
        let func_index = self.builder().add_import_function_sig(
            string_view::of(c"f"),
            sig.p(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut code: [u8; 10] = [
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            2,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_LOCAL_GET as u8,
            3,
            EXPR_CALL_FUNCTION as u8,
            func_index as u8,
        ];
        self.add_exported_function(string_view::of(c"g"), code.p().cast(), rt::len(code.p()), sig.p());
        rt::object!(mut types = vec::<unique_ptr<ValType, destroyer>>::make_with_4_args(Ptr::to(&mut rt::scoped(ValType::make(ValKind::I32)).0), Ptr::to(&mut rt::scoped(ValType::make(ValKind::I64)).0), Ptr::to(&mut rt::scoped(ValType::make(ValKind::I64)).0), Ptr::to(&mut rt::scoped(ValType::make(ValKind::I32)).0)));
        rt::scoped!(unique_ptr<FuncType, destroyer>, func_type = {
            rt::object!(vec<unique_ptr<ValType, destroyer>>, t = types.deep_copy());
            rt::object!(vec<unique_ptr<ValType, destroyer>>, t_2 = types.deep_copy());
            FuncType::make(t, t_2)
        });
        rt::scoped!(unique_ptr<Func, destroyer>, callback = Func::make(self.store(), func_type.get(), Some(callback_plain)));
        rt::object!(mut imports = vec::<Ptr<Extern>>::make_with_args_func(callback.get()));
        self.instantiate(imports.p());
        let run_func = self.get_exported_function(0);
        let mut args = rt::room!(vec<Val>);
        {
            rt::object!(t = Val::i32_with_i32(1));
            rt::object!(t_2 = Val::i64_with_isize(2));
            rt::object!(t_3 = Val::i64_with_isize(3));
            rt::object!(t_4 = Val::i32_with_i32(4));
            vec::make_with_4_args(args.p(), t, t_2, t_3, t_4);
        }
        let _args = rt::guard(args.p());
        rt::object!(mut results = vec::<Val>::make_uninitialized(4));
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = run_func.call(args.p(), results.p()));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/multi-return.cc", 50);
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut results.index_mut(0).i32()),
            i32,
            i32,
            c"4",
            c"results[0].i32()",
            c"../../test/wasm-api-tests/multi-return.cc",
            51
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut results.index_mut(1).i64()),
            i32,
            isize,
            c"3",
            c"results[1].i64()",
            c"../../test/wasm-api-tests/multi-return.cc",
            52
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut results.index_mut(2).i64()),
            i32,
            isize,
            c"2",
            c"results[2].i64()",
            c"../../test/wasm-api-tests/multi-return.cc",
            53
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut results.index_mut(3).i32()),
            i32,
            i32,
            c"1",
            c"results[3].i32()",
            c"../../test/wasm-api-tests/multi-return.cc",
            54
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MultiReturn".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/multi-return.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    26,
                ))
                .0,
            ),
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/multi-return.cc".p(),
                26,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/multi-return.cc".p(),
                26,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestMultiReturnTest>(
                    TestFactoryImpl::<WasmCapiTestMultiReturnTest>::new_wasm_capi_test_multi_return_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiTestMultiReturnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_MULTI_RETURN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestMultiReturnTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestMultiReturnTest),
    pub delete: unsafe fn(*mut WasmCapiTestMultiReturnTest),
    pub set_up: unsafe fn(*mut WasmCapiTestMultiReturnTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestMultiReturnTest),
    pub test_body: unsafe fn(*mut WasmCapiTestMultiReturnTest),
    pub setup: unsafe fn(*mut WasmCapiTestMultiReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_MULTI_RETURN_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestMultiReturnTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmCapiTestMultiReturnTestVtable {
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
