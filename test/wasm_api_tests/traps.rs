// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/traps.cc

use std::ptr;
use crate::imports::strncmp;
use crate::lib::memory::{UniquePtrWasmCapiTestTrapsTest, allocator, make_unique, shared_ptr, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::value_type::{ValueType, WASM_I32, WASM_I32_STATIC};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_module_builder::ImportEncoding;
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_CATCH_ALL, EXPR_END, EXPR_I32_CONST, EXPR_TRY, EXPR_UNREACHABLE,
};
use crate::src::wasm::wasm_result::Result;
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq, expect_eq_2, expect_eq_3, expect_ne,
    expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::wasm_api::wasm::{
    Extern, Frame, Func, FuncType, Name, Store, Trap, Val, ValKind, ValType, destroyer, vec,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn fail_callback(
    env: Ptr<rt::c_void>,
    arg: Ptr<vec<Val>>,
    results: Ptr<vec<Val>>,
) -> unique_ptr<Trap, destroyer> {
    let store = env.cast::<Store>();
    rt::object!(mut message = Name::make_with_string(Ptr::to(&mut rt::scoped(string::with_value(c"callback abort".p(), rt::zeroed!(allocator<i8>))).0)));
    Trap::make(store, message.p())
}

pub unsafe fn fail_callback_plain(
    p0: *mut rt::c_void,
    p1: *const vec<Val>,
    p2: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    fail_callback(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn expect_message(expected: Ptr<i8>, message: Ptr<Name>) {
    let len: usize = rt::strlen(expected);
    expect_eq!(
        len.p(),
        Ptr::to(&mut message.size()),
        usize,
        usize,
        c"len",
        c"message.size()",
        c"../../test/wasm-api-tests/traps.cc",
        30
    );
    expect_eq_2!(
        Ptr::to(&mut 0),
        Ptr::to(&mut strncmp(expected.raw(), message.get().raw(), len)),
        i32,
        i32,
        c"0",
        c"strncmp(expected, message.get(), len)",
        c"../../test/wasm-api-tests/traps.cc",
        31
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestTrapsTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestTrapsTest, base: WasmCapiTest);

impl WasmCapiTestTrapsTest {
    pub unsafe fn test_body(&self) {
        let mut i32_type: [ValueType; 1] = [WASM_I32.to_value_type()];
        let mut sig = FunctionSig::new(1, 0, i32_type.p().cast());
        let callback_index = self.builder().add_import_function_sig(
            string_view::of(c"callback"),
            sig.p(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut code: [u8; 2] = [EXPR_CALL_FUNCTION as u8, callback_index as u8];
        self.add_exported_function(string_view::of(c"callback"), code.p().cast(), rt::len(code.p()), sig.p());
        let mut code2: [u8; 2] = [EXPR_CALL_FUNCTION as u8, 3];
        self.add_exported_function(string_view::of(c"unreachable"), code2.p().cast(), rt::len(code2.p()), sig.p());
        // The first constant is a 4-byte dummy so that the {unreachable} trap
        // has a more interesting offset. This is called by code2.
        let mut code3: [u8; 7] = [
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 14) & ((1 << 7) - 1)) as u8,
            EXPR_UNREACHABLE as u8,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
        ];
        self.add_function(code3.p().cast(), rt::len(code3.p()), sig.p());
        // Check that traps returned from a C callback are uncatchable in Wasm.
        let mut code4: [u8; 12] = [
            EXPR_TRY as u8,
            WASM_I32_STATIC.p().value_type_code(),
            EXPR_CALL_FUNCTION as u8,
            callback_index as u8,
            EXPR_CATCH_ALL as u8,
            EXPR_I32_CONST as u8,
            (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_END as u8,
        ];
        self.add_exported_function(string_view::of(c"uncatchable"), code4.p().cast(), rt::len(code4.p()), sig.p());
        rt::scoped!(unique_ptr<FuncType, destroyer>, func_type = {
            rt::object!(t = vec::<unique_ptr<ValType, destroyer>>::make());
            rt::scoped!(unique_ptr<ValType, destroyer>, t_3 = ValType::make(ValKind::I32));
            rt::object!(t_2 = vec::<unique_ptr<ValType, destroyer>>::make_with_arg(t_3.p()));
            FuncType::make(t, t_2)
        });
        rt::scoped!(unique_ptr<Func, destroyer>, cpp_callback = Func::make_with_env(self.store(), func_type.get(), Some(fail_callback_plain), self.store().cast(), None));
        rt::object!(mut imports = vec::<Ptr<Extern>>::make_with_args_func(cpp_callback.get()));
        self.instantiate(imports.p());
        // Use internal machinery to parse the module to find the function offsets.
        // This makes the test more robust than hardcoding them.
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result =
                decode_wasm_module(WasmEnabledFeatures::all(), self.wire_bytes(), false, unused_detected_features.p())
        );
        assert_true!(result.ok(), c"../../test/wasm-api-tests/traps.cc", c"result.ok()", 70);
        let func1 = result.value().functions.index_mut(1);
        let func2 = result.value().functions.index_mut(2);
        let func3 = result.value().functions.index_mut(3);
        let func1_offset = func1.code.offset();
        let func2_offset = func2.code.offset();
        let func3_offset = func3.code.offset();
        let cpp_trapping_func = self.get_exported_function(0);
        rt::object!(mut empty_rets = vec::<Val>::make_uninitialized(0));
        rt::scoped!(unique_ptr<Trap, destroyer>, cpp_trap = {
            rt::object!(t = vec::<Val>::make_uninitialized(0));
            cpp_trapping_func.call(t, empty_rets.p())
        });
        expect_ne!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut cpp_trap.get()),
            Trap,
            c"cpp_trap.get()",
            c"../../test/wasm-api-tests/traps.cc",
            82
        );
        {
            rt::object!(Name, t = cpp_trap.message());
            expect_message(c"Uncaught Error: callback abort".p(), t);
        }
        rt::scoped!(unique_ptr<Frame, destroyer>, frame = cpp_trap.origin());
        expect_true!(
            frame.instance().same(self.instance().cast()),
            c"../../test/wasm-api-tests/traps.cc",
            c"frame->instance()->same(instance())",
            85
        );
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut frame.func_index()),
            c"1u",
            c"frame->func_index()",
            c"../../test/wasm-api-tests/traps.cc",
            86
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut frame.func_offset()),
            u32,
            usize,
            c"1u",
            c"frame->func_offset()",
            c"../../test/wasm-api-tests/traps.cc",
            87
        );
        expect_eq!(
            Ptr::to(&mut (func1_offset as usize).wrapping_add(frame.func_offset())),
            Ptr::to(&mut frame.module_offset()),
            usize,
            usize,
            c"func1_offset + frame->func_offset()",
            c"frame->module_offset()",
            c"../../test/wasm-api-tests/traps.cc",
            88
        );
        rt::object!(vec<unique_ptr<Frame, destroyer>>, trace = cpp_trap.trace());
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut trace.size()),
            u32,
            usize,
            c"1u",
            c"trace.size()",
            c"../../test/wasm-api-tests/traps.cc",
            90
        );
        frame.reset(trace.index_mut(0).release());
        expect_true!(
            frame.instance().same(self.instance().cast()),
            c"../../test/wasm-api-tests/traps.cc",
            c"frame->instance()->same(instance())",
            92
        );
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut frame.func_index()),
            c"1u",
            c"frame->func_index()",
            c"../../test/wasm-api-tests/traps.cc",
            93
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut frame.func_offset()),
            u32,
            usize,
            c"1u",
            c"frame->func_offset()",
            c"../../test/wasm-api-tests/traps.cc",
            94
        );
        expect_eq!(
            Ptr::to(&mut (func1_offset as usize).wrapping_add(frame.func_offset())),
            Ptr::to(&mut frame.module_offset()),
            usize,
            usize,
            c"func1_offset + frame->func_offset()",
            c"frame->module_offset()",
            c"../../test/wasm-api-tests/traps.cc",
            95
        );
        let wasm_trapping_func = self.get_exported_function(1);
        rt::scoped!(unique_ptr<Trap, destroyer>, wasm_trap = {
            rt::object!(t = vec::<Val>::make_uninitialized(0));
            wasm_trapping_func.call(t, empty_rets.p())
        });
        expect_ne!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut wasm_trap.get()),
            Trap,
            c"wasm_trap.get()",
            c"../../test/wasm-api-tests/traps.cc",
            100
        );
        {
            rt::object!(Name, t = wasm_trap.message());
            expect_message(c"Uncaught RuntimeError: unreachable".p(), t);
        }
        frame.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(wasm_trap.origin()).0));
        expect_true!(
            frame.instance().same(self.instance().cast()),
            c"../../test/wasm-api-tests/traps.cc",
            c"frame->instance()->same(instance())",
            103
        );
        expect_eq_3!(
            Ptr::to(&mut 3),
            Ptr::to(&mut frame.func_index()),
            c"3u",
            c"frame->func_index()",
            c"../../test/wasm-api-tests/traps.cc",
            104
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut frame.func_offset()),
            u32,
            usize,
            c"5u",
            c"frame->func_offset()",
            c"../../test/wasm-api-tests/traps.cc",
            105
        );
        expect_eq!(
            Ptr::to(&mut (func3_offset as usize).wrapping_add(frame.func_offset())),
            Ptr::to(&mut frame.module_offset()),
            usize,
            usize,
            c"func3_offset + frame->func_offset()",
            c"frame->module_offset()",
            c"../../test/wasm-api-tests/traps.cc",
            106
        );
        {
            rt::object!(vec<unique_ptr<Frame, destroyer>>, t = wasm_trap.trace());
            trace.assign_move(t);
        }
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut trace.size()),
            u32,
            usize,
            c"2u",
            c"trace.size()",
            c"../../test/wasm-api-tests/traps.cc",
            108
        );
        frame.reset(trace.index_mut(0).release());
        expect_true!(
            frame.instance().same(self.instance().cast()),
            c"../../test/wasm-api-tests/traps.cc",
            c"frame->instance()->same(instance())",
            111
        );
        expect_eq_3!(
            Ptr::to(&mut 3),
            Ptr::to(&mut frame.func_index()),
            c"3u",
            c"frame->func_index()",
            c"../../test/wasm-api-tests/traps.cc",
            112
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut frame.func_offset()),
            u32,
            usize,
            c"5u",
            c"frame->func_offset()",
            c"../../test/wasm-api-tests/traps.cc",
            113
        );
        expect_eq!(
            Ptr::to(&mut (func3_offset as usize).wrapping_add(frame.func_offset())),
            Ptr::to(&mut frame.module_offset()),
            usize,
            usize,
            c"func3_offset + frame->func_offset()",
            c"frame->module_offset()",
            c"../../test/wasm-api-tests/traps.cc",
            114
        );
        frame.reset(trace.index_mut(1).release());
        expect_true!(
            frame.instance().same(self.instance().cast()),
            c"../../test/wasm-api-tests/traps.cc",
            c"frame->instance()->same(instance())",
            117
        );
        expect_eq_3!(
            Ptr::to(&mut 2),
            Ptr::to(&mut frame.func_index()),
            c"2u",
            c"frame->func_index()",
            c"../../test/wasm-api-tests/traps.cc",
            118
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut frame.func_offset()),
            u32,
            usize,
            c"1u",
            c"frame->func_offset()",
            c"../../test/wasm-api-tests/traps.cc",
            119
        );
        expect_eq!(
            Ptr::to(&mut (func2_offset as usize).wrapping_add(frame.func_offset())),
            Ptr::to(&mut frame.module_offset()),
            usize,
            usize,
            c"func2_offset + frame->func_offset()",
            c"frame->module_offset()",
            c"../../test/wasm-api-tests/traps.cc",
            120
        );
        let wasm_uncatchable_func = self.get_exported_function(2);
        rt::object!(mut args = vec::<Val>::make_uninitialized(0));
        rt::object!(mut results = vec::<Val>::make_with_arg(Ptr::to(&mut rt::scoped(Val::with_f64(3.14)).0))); // Sentinel value.
        rt::scoped!(unique_ptr<Trap, destroyer>, uncatchable_trap = wasm_uncatchable_func.call(args.p(), results.p()));
        expect_ne!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut uncatchable_trap.get()),
            Trap,
            c"uncatchable_trap.get()",
            c"../../test/wasm-api-tests/traps.cc",
            126
        );
        expect_eq_2!(
            Ptr::to(&mut ValKind::F64),
            Ptr::to(&mut results.index_mut(0).kind()),
            ValKind,
            ValKind,
            c"::wasm::ValKind::F64",
            c"results[0].kind()",
            c"../../test/wasm-api-tests/traps.cc",
            127
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Traps".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/traps.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    36,
                ))
                .0,
            ),
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/traps.cc".p(), 36),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/traps.cc".p(),
                36,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestTrapsTest>(TestFactoryImpl::<
                    WasmCapiTestTrapsTest,
                >::new_wasm_capi_test_traps_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiTestTrapsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_TRAPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestTrapsTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestTrapsTest),
    pub delete: unsafe fn(*mut WasmCapiTestTrapsTest),
    pub set_up: unsafe fn(*mut WasmCapiTestTrapsTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestTrapsTest),
    pub test_body: unsafe fn(*mut WasmCapiTestTrapsTest),
    pub setup: unsafe fn(*mut WasmCapiTestTrapsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_TRAPS_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestTrapsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmCapiTestTrapsTestVtable {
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
