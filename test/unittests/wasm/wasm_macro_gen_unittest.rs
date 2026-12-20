// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-macro-gen-unittest.cc

use crate::lib::memory::{
    UniquePtrWasmMacroGenTestBrTableTest, UniquePtrWasmMacroGenTestCallFunctionTest,
    UniquePtrWasmMacroGenTestCallIndirectTest, UniquePtrWasmMacroGenTestConstantsTest,
    UniquePtrWasmMacroGenTestConversionsTest, UniquePtrWasmMacroGenTestExpressionsTest,
    UniquePtrWasmMacroGenTestFloat32OpsTest, UniquePtrWasmMacroGenTestFloat64OpsTest,
    UniquePtrWasmMacroGenTestInt32OpsTest, UniquePtrWasmMacroGenTestInt64OpsTest,
    UniquePtrWasmMacroGenTestLoadsAndStoresTest, UniquePtrWasmMacroGenTestLoadsAndStoresWithOffsetTest,
    UniquePtrWasmMacroGenTestMacroStatementsTest, UniquePtrWasmMacroGenTestStatementsTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::wasm::wasm_constants::VOID_CODE;
use crate::src::wasm::wasm_opcodes::{
    EXPR_BLOCK, EXPR_BR, EXPR_BR_IF, EXPR_BR_TABLE, EXPR_CALL_FUNCTION, EXPR_CALL_INDIRECT, EXPR_ELSE, EXPR_END,
    EXPR_F32_ABS, EXPR_F32_ADD, EXPR_F32_CEIL, EXPR_F32_CONST, EXPR_F32_CONVERT_F64, EXPR_F32_COPY_SIGN, EXPR_F32_DIV,
    EXPR_F32_EQ, EXPR_F32_FLOOR, EXPR_F32_GE, EXPR_F32_GT, EXPR_F32_LE, EXPR_F32_LT, EXPR_F32_MAX, EXPR_F32_MIN,
    EXPR_F32_MUL, EXPR_F32_NEAREST_INT, EXPR_F32_NEG, EXPR_F32_REINTERPRET_I32, EXPR_F32_SQRT, EXPR_F32_SUB,
    EXPR_F32_S_CONVERT_I32, EXPR_F32_S_CONVERT_I64, EXPR_F32_TRUNC, EXPR_F32_U_CONVERT_I32, EXPR_F32_U_CONVERT_I64,
    EXPR_F64_ABS, EXPR_F64_ADD, EXPR_F64_CEIL, EXPR_F64_CONST, EXPR_F64_CONVERT_F32, EXPR_F64_COPY_SIGN, EXPR_F64_DIV,
    EXPR_F64_EQ, EXPR_F64_FLOOR, EXPR_F64_GE, EXPR_F64_GT, EXPR_F64_LE, EXPR_F64_LT, EXPR_F64_MAX, EXPR_F64_MIN,
    EXPR_F64_MUL, EXPR_F64_NEAREST_INT, EXPR_F64_NEG, EXPR_F64_REINTERPRET_I64, EXPR_F64_SQRT, EXPR_F64_SUB,
    EXPR_F64_S_CONVERT_I32, EXPR_F64_S_CONVERT_I64, EXPR_F64_TRUNC, EXPR_F64_U_CONVERT_I32, EXPR_F64_U_CONVERT_I64,
    EXPR_GLOBAL_SET, EXPR_I32_ADD, EXPR_I32_AND, EXPR_I32_CLZ, EXPR_I32_CONST, EXPR_I32_CONVERT_I64, EXPR_I32_CTZ,
    EXPR_I32_DIV_S, EXPR_I32_DIV_U, EXPR_I32_EQ, EXPR_I32_EQZ, EXPR_I32_GE_S, EXPR_I32_GE_U, EXPR_I32_GT_S,
    EXPR_I32_GT_U, EXPR_I32_IOR, EXPR_I32_LE_S, EXPR_I32_LE_U, EXPR_I32_LT_S, EXPR_I32_LT_U, EXPR_I32_MUL,
    EXPR_I32_POPCNT, EXPR_I32_REM_S, EXPR_I32_REM_U, EXPR_I32_ROL, EXPR_I32_ROR, EXPR_I32_SHL, EXPR_I32_SHR_S,
    EXPR_I32_SHR_U, EXPR_I32_SUB, EXPR_I32_S_CONVERT_F32, EXPR_I32_S_CONVERT_F64, EXPR_I32_U_CONVERT_F32,
    EXPR_I32_U_CONVERT_F64, EXPR_I32_XOR, EXPR_I64_ADD, EXPR_I64_AND, EXPR_I64_CLZ, EXPR_I64_CONST, EXPR_I64_CTZ,
    EXPR_I64_DIV_S, EXPR_I64_DIV_U, EXPR_I64_EQ, EXPR_I64_EQZ, EXPR_I64_GE_S, EXPR_I64_GE_U, EXPR_I64_GT_S,
    EXPR_I64_GT_U, EXPR_I64_IOR, EXPR_I64_LE_S, EXPR_I64_LE_U, EXPR_I64_LT_S, EXPR_I64_LT_U, EXPR_I64_MUL,
    EXPR_I64_POPCNT, EXPR_I64_REM_S, EXPR_I64_REM_U, EXPR_I64_ROL, EXPR_I64_ROR, EXPR_I64_SHL, EXPR_I64_SHR_S,
    EXPR_I64_SHR_U, EXPR_I64_SUB, EXPR_I64_S_CONVERT_F32, EXPR_I64_S_CONVERT_F64, EXPR_I64_S_CONVERT_I32,
    EXPR_I64_U_CONVERT_F32, EXPR_I64_U_CONVERT_F64, EXPR_I64_U_CONVERT_I32, EXPR_I64_XOR, EXPR_IF, EXPR_LOCAL_GET,
    EXPR_LOCAL_SET, EXPR_LOOP, EXPR_NOP, EXPR_RETURN, EXPR_SELECT,
};
use crate::test_::common::wasm::wasm_macro_gen::{br_target, load_store_opcode_of, to_byte};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_macro_gen_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl WasmMacroGenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const WASM_MACRO_GEN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest),
    pub delete: unsafe fn(*mut WasmMacroGenTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTest),
    pub setup: unsafe fn(*mut WasmMacroGenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTestVtable {
            destroy: WasmMacroGenTest::destroy,
            delete: |p0| unsafe {
                WasmMacroGenTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestConstantsTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestConstantsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let code: [u8; 2] = [EXPR_I32_CONST as u8, 1 & (1u8 << 7).wrapping_sub(1)];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(2)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &2,
                    &size_of::<[u8; 2]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            23,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 2] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(2)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &2,
                    &size_of::<[u8; 2]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            24,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 2] = [EXPR_I32_CONST as u8, 234 & (1u8 << 7).wrapping_sub(1)];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(2)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &2,
                    &size_of::<[u8; 2]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            26,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 2] = [EXPR_I32_CONST as u8, 54 & (1u8 << 7).wrapping_sub(1)];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(2)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &2,
                    &size_of::<[u8; 2]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            27,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 2] = [EXPR_I32_CONST as u8, 1 & (1u8 << 7).wrapping_sub(1)];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(2)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &2,
                    &size_of::<[u8; 2]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            29,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [
                EXPR_I32_CONST as u8,
                (200 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((200i32 >> 7) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            30,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 4] = [
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10000i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10000i32 >> 14) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            31,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                (186 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((-9828934i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-9828934i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                ((-9828934i32 >> 21) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            32,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 6] = [
                EXPR_I32_CONST as u8,
                (58 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((-1119828934i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-1119828934i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-1119828934i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((-1119828934i32 >> 28) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(6)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &6,
                    &size_of::<[u8; 6]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            33,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 2] = [EXPR_I64_CONST as u8, 1 & (1u8 << 7).wrapping_sub(1)];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(2)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &2,
                    &size_of::<[u8; 2]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            35,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [
                EXPR_I64_CONST as u8,
                (44 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((300isize >> 7) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            36,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 4] = [
                EXPR_I64_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10000isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10000isize >> 14) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            37,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I64_CONST as u8,
                (186 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((-9828934isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-9828934isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                ((-9828934isize >> 21) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            38,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 6] = [
                EXPR_I64_CONST as u8,
                (58 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((-1119828934isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-1119828934isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-1119828934isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((-1119828934isize >> 28) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(6)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &6,
                    &size_of::<[u8; 6]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            39,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 10] = [
                EXPR_I64_CONST as u8,
                (240 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0x123456789ABCDEF0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x123456789ABCDEF0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x123456789ABCDEF0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x123456789ABCDEF0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x123456789ABCDEF0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x123456789ABCDEF0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x123456789ABCDEF0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0x123456789ABCDEF0isize >> 56) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(10)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &10,
                    &size_of::<[u8; 10]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            40,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&1.0) as u8,
                (bit_cast::<f32, u32>(&1.0) >> 8) as u8,
                (bit_cast::<f32, u32>(&1.0) >> 16) as u8,
                (bit_cast::<f32, u32>(&1.0) >> 24) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            42,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&10000.0) as u8,
                (bit_cast::<f32, u32>(&10000.0) >> 8) as u8,
                (bit_cast::<f32, u32>(&10000.0) >> 16) as u8,
                (bit_cast::<f32, u32>(&10000.0) >> 24) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            43,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&-9828934.0) as u8,
                (bit_cast::<f32, u32>(&-9828934.0) >> 8) as u8,
                (bit_cast::<f32, u32>(&-9828934.0) >> 16) as u8,
                (bit_cast::<f32, u32>(&-9828934.0) >> 24) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 9] = [
                EXPR_F64_CONST as u8,
                bit_cast::<f64, usize>(&1.5) as u8,
                (bit_cast::<f64, usize>(&1.5) >> 8) as u8,
                (bit_cast::<f64, usize>(&1.5) >> 16) as u8,
                (bit_cast::<f64, usize>(&1.5) >> 24) as u8,
                (bit_cast::<f64, usize>(&1.5) >> 32) as u8,
                (bit_cast::<f64, usize>(&1.5) >> 40) as u8,
                (bit_cast::<f64, usize>(&1.5) >> 48) as u8,
                (bit_cast::<f64, usize>(&1.5) >> 56) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(9)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &9,
                    &size_of::<[u8; 9]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 9] = [
                EXPR_F64_CONST as u8,
                bit_cast::<f64, usize>(&10200.0) as u8,
                (bit_cast::<f64, usize>(&10200.0) >> 8) as u8,
                (bit_cast::<f64, usize>(&10200.0) >> 16) as u8,
                (bit_cast::<f64, usize>(&10200.0) >> 24) as u8,
                (bit_cast::<f64, usize>(&10200.0) >> 32) as u8,
                (bit_cast::<f64, usize>(&10200.0) >> 40) as u8,
                (bit_cast::<f64, usize>(&10200.0) >> 48) as u8,
                (bit_cast::<f64, usize>(&10200.0) >> 56) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(9)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &9,
                    &size_of::<[u8; 9]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let code: [u8; 9] = [
            EXPR_F64_CONST as u8,
            bit_cast::<f64, usize>(&-9818934.0) as u8,
            (bit_cast::<f64, usize>(&-9818934.0) >> 8) as u8,
            (bit_cast::<f64, usize>(&-9818934.0) >> 16) as u8,
            (bit_cast::<f64, usize>(&-9818934.0) >> 24) as u8,
            (bit_cast::<f64, usize>(&-9818934.0) >> 32) as u8,
            (bit_cast::<f64, usize>(&-9818934.0) >> 40) as u8,
            (bit_cast::<f64, usize>(&-9818934.0) >> 48) as u8,
            (bit_cast::<f64, usize>(&-9818934.0) >> 56) as u8,
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(9)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &9,
                &size_of::<[u8; 9]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestConstantsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Constants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    22,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                22,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                22,
            ),
            UniquePtrWasmMacroGenTestConstantsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestConstantsTest>>(
                    TestFactoryImplVtable::<WasmMacroGenTestConstantsTest>::new_wasm_macro_gen_test_constants_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestConstantsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_CONSTANTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestConstantsTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestConstantsTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestConstantsTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestConstantsTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestConstantsTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestConstantsTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestConstantsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_CONSTANTS_TEST_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTestConstantsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTestConstantsTestVtable {
            destroy: WasmMacroGenTestConstantsTest::destroy,
            delete: |p0| unsafe {
                WasmMacroGenTestConstantsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmMacroGenTestConstantsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestStatementsTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestStatementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(1)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &1,
                &size_of::<[u8; 1]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(1)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &1,
                &size_of::<[u8; 1]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let code: [u8; 4] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_LOCAL_SET as u8, 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            55,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 4] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_GLOBAL_SET as u8, 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            57,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 7] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Int32(), true) as u8,
                0,
                0,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(7)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &7,
                    &size_of::<[u8; 7]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            59,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 6] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_NOP as u8,
                EXPR_END as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(6)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &6,
                    &size_of::<[u8; 6]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            61,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 8] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_NOP as u8,
                EXPR_ELSE as u8,
                EXPR_NOP as u8,
                EXPR_END as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(8)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &8,
                    &size_of::<[u8; 8]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            63,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_SELECT as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            65,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let code: [u8; 4] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_BR_IF as u8, 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            68,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(4)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &4,
                &size_of::<[u8; 4]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(5)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &5,
                &size_of::<[u8; 5]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(6)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &6,
                &size_of::<[u8; 6]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(5)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &5,
                &size_of::<[u8; 5]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(4)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &4,
                &size_of::<[u8; 4]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(5)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &5,
                &size_of::<[u8; 5]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(6)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &6,
                &size_of::<[u8; 6]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(5)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &5,
                &size_of::<[u8; 5]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let code: [u8; 7] = [
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_BR_IF as u8,
                0,
                EXPR_END as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(7)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &7,
                    &size_of::<[u8; 7]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            80,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(1)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &1,
                &size_of::<[u8; 1]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_RETURN as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            83,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(1)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &1,
                &size_of::<[u8; 1]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_MACRO_GEN_TEST_STATEMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_statements_test_test_info() {
    *WASM_MACRO_GEN_TEST_STATEMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestStatementsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Statements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                51,
            ),
            UniquePtrWasmMacroGenTestStatementsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestStatementsTest>>(
                    TestFactoryImplVtable::<WasmMacroGenTestStatementsTest>::new_wasm_macro_gen_test_statements_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestStatementsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_STATEMENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestStatementsTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestStatementsTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestStatementsTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestStatementsTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestStatementsTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestStatementsTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestStatementsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_STATEMENTS_TEST_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTestStatementsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTestStatementsTestVtable {
            destroy: WasmMacroGenTestStatementsTest::destroy,
            delete: |p0| unsafe {
                WasmMacroGenTestStatementsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmMacroGenTestStatementsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestMacroStatementsTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestMacroStatementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let code: [u8; 11] = [
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_NOP as u8,
                EXPR_BR as u8,
                1,
                EXPR_END as u8,
                EXPR_END as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(11)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &11,
                    &size_of::<[u8; 11]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            89,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(7)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &7,
                &size_of::<[u8; 7]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(7)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &7,
                &size_of::<[u8; 7]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_MACRO_GEN_TEST_MACRO_STATEMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_macro_statements_test_test_info() {
    *WASM_MACRO_GEN_TEST_MACRO_STATEMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestMacroStatementsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MacroStatements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                88,
            ),
            UniquePtrWasmMacroGenTestMacroStatementsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestMacroStatementsTest>>(TestFactoryImplVtable::<WasmMacroGenTestMacroStatementsTest>::new_wasm_macro_gen_test_macro_statements_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestMacroStatementsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_MACRO_STATEMENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestMacroStatementsTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestMacroStatementsTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestMacroStatementsTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestMacroStatementsTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestMacroStatementsTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestMacroStatementsTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestMacroStatementsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_MACRO_STATEMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmMacroGenTestMacroStatementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTestMacroStatementsTestVtable {
        destroy: WasmMacroGenTestMacroStatementsTest::destroy,
        delete: |p0| unsafe {
            WasmMacroGenTestMacroStatementsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmMacroGenTestMacroStatementsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestBrTableTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestBrTableTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_BR_TABLE as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                br_target!(),
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let code: [u8; 6] = [
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_BR_TABLE as u8,
            2 & (1u8 << 7).wrapping_sub(1),
            br_target!(),
            br_target!(),
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(6)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &6,
                &size_of::<[u8; 6]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_MACRO_GEN_TEST_BR_TABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_br_table_test_test_info() {
    *WASM_MACRO_GEN_TEST_BR_TABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestBrTableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BrTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    96,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                96,
            ),
            UniquePtrWasmMacroGenTestBrTableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestBrTableTest>>(
                    TestFactoryImplVtable::<WasmMacroGenTestBrTableTest>::new_wasm_macro_gen_test_br_table_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestBrTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_BR_TABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestBrTableTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestBrTableTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestBrTableTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestBrTableTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestBrTableTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestBrTableTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestBrTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_BR_TABLE_TEST_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTestBrTableTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTestBrTableTestVtable {
            destroy: WasmMacroGenTestBrTableTest::destroy,
            delete: |p0| unsafe {
                WasmMacroGenTestBrTableTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmMacroGenTestBrTableTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestExpressionsTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestExpressionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0,
                0,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            108,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Float64(), false) as u8,
                0,
                0,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            109,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Float32(), false) as u8,
                0,
                0,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            110,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_EQZ as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            112,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 4] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_BR as u8, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            114,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 6] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_BR_IF as u8,
                1,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(6)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &6,
                    &size_of::<[u8; 6]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            115,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] =
                [EXPR_BLOCK as u8, VOID_CODE, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_END as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            117,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 6] = [
                EXPR_BLOCK as u8,
                VOID_CODE,
                EXPR_NOP as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_END as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(6)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &6,
                    &size_of::<[u8; 6]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            118,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 7] = [
                EXPR_BLOCK as u8,
                VOID_CODE,
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_END as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(7)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &7,
                    &size_of::<[u8; 7]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            119,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] =
                [EXPR_LOOP as u8, VOID_CODE, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_END as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            121,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 6] = [
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_NOP as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_END as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(6)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &6,
                    &size_of::<[u8; 6]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            122,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let code: [u8; 7] = [
            EXPR_LOOP as u8,
            VOID_CODE,
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_END as u8,
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(7)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &7,
                &size_of::<[u8; 7]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_MACRO_GEN_TEST_EXPRESSIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_expressions_test_test_info() {
    *WASM_MACRO_GEN_TEST_EXPRESSIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestExpressionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Expressions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrWasmMacroGenTestExpressionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestExpressionsTest>>(
                    TestFactoryImplVtable::<WasmMacroGenTestExpressionsTest>::new_wasm_macro_gen_test_expressions_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestExpressionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_EXPRESSIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestExpressionsTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestExpressionsTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestExpressionsTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestExpressionsTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestExpressionsTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestExpressionsTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestExpressionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_EXPRESSIONS_TEST_VTABLE: rt::Const<
    (rt::VTable<WasmMacroGenTestExpressionsTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTestExpressionsTestVtable {
        destroy: WasmMacroGenTestExpressionsTest::destroy,
        delete: |p0| unsafe {
            WasmMacroGenTestExpressionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmMacroGenTestExpressionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestCallFunctionTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestCallFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let code: [u8; 4] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_CALL_FUNCTION as u8, 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            131,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let code: [u8; 6] = [
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_CALL_FUNCTION as u8,
            1,
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(6)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &6,
                &size_of::<[u8; 6]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_MACRO_GEN_TEST_CALL_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_call_function_test_test_info() {
    *WASM_MACRO_GEN_TEST_CALL_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestCallFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CallFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                126,
            ),
            UniquePtrWasmMacroGenTestCallFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestCallFunctionTest>>(TestFactoryImplVtable::<WasmMacroGenTestCallFunctionTest>::new_wasm_macro_gen_test_call_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestCallFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_CALL_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestCallFunctionTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestCallFunctionTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestCallFunctionTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestCallFunctionTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestCallFunctionTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestCallFunctionTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestCallFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_CALL_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmMacroGenTestCallFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTestCallFunctionTestVtable {
        destroy: WasmMacroGenTestCallFunctionTest::destroy,
        delete: |p0| unsafe {
            WasmMacroGenTestCallFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmMacroGenTestCallFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestCallIndirectTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestCallIndirectTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let code: [u8; 5] =
                [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_CALL_INDIRECT as u8, to_byte(0), 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            136,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] =
                [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_CALL_INDIRECT as u8, to_byte(1), 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            137,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] =
                [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_CALL_INDIRECT as u8, to_byte(11), 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            138,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 7] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_INDIRECT as u8,
                to_byte(0),
                0,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(7)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &7,
                    &size_of::<[u8; 7]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            140,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let code: [u8; 9] = [
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_CALL_INDIRECT as u8,
            to_byte(1),
            0,
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(9)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &9,
                &size_of::<[u8; 9]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_MACRO_GEN_TEST_CALL_INDIRECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_call_indirect_test_test_info() {
    *WASM_MACRO_GEN_TEST_CALL_INDIRECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestCallIndirectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CallIndirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrWasmMacroGenTestCallIndirectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestCallIndirectTest>>(TestFactoryImplVtable::<WasmMacroGenTestCallIndirectTest>::new_wasm_macro_gen_test_call_indirect_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestCallIndirectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_CALL_INDIRECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestCallIndirectTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestCallIndirectTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestCallIndirectTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestCallIndirectTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestCallIndirectTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestCallIndirectTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestCallIndirectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_CALL_INDIRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmMacroGenTestCallIndirectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTestCallIndirectTestVtable {
        destroy: WasmMacroGenTestCallIndirectTest::destroy,
        delete: |p0| unsafe {
            WasmMacroGenTestCallIndirectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmMacroGenTestCallIndirectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestInt32OpsTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestInt32OpsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            145,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_SUB as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            146,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_MUL as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            147,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_DIV_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            148,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_DIV_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            149,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_REM_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            150,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_REM_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            151,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_AND as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            152,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_IOR as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            153,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_XOR as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            154,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_SHL as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            155,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_SHR_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            156,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_SHR_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            157,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ROR as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            158,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ROL as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            159,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_EQ as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            160,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_LT_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            162,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_LE_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            163,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_LT_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            164,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_LE_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            165,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_GT_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            167,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_GE_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            168,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_GT_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            169,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_GE_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            170,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_CLZ as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            172,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_CTZ as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            173,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_POPCNT as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            174,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_EQZ as u8];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(3)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &3,
                &size_of::<[u8; 3]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_MACRO_GEN_TEST_INT32_OPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_int32_ops_test_test_info() {
    *WASM_MACRO_GEN_TEST_INT32_OPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestInt32OpsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int32Ops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                144,
            ),
            UniquePtrWasmMacroGenTestInt32OpsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestInt32OpsTest>>(
                    TestFactoryImplVtable::<WasmMacroGenTestInt32OpsTest>::new_wasm_macro_gen_test_int32_ops_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestInt32OpsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_INT32_OPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestInt32OpsTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestInt32OpsTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestInt32OpsTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestInt32OpsTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestInt32OpsTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestInt32OpsTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestInt32OpsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_INT32_OPS_TEST_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTestInt32OpsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTestInt32OpsTestVtable {
            destroy: WasmMacroGenTestInt32OpsTest::destroy,
            delete: |p0| unsafe {
                WasmMacroGenTestInt32OpsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmMacroGenTestInt32OpsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestInt64OpsTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestInt64OpsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_ADD as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            180,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_SUB as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            181,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_MUL as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            182,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_DIV_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            183,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_DIV_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            184,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_REM_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            185,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_REM_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            186,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_AND as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            187,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_IOR as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            188,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_XOR as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            189,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_SHL as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            190,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_SHR_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            191,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_SHR_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            192,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_ROR as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            193,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_ROL as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            194,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_EQ as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            195,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_LT_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            197,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_LE_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            198,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_LT_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            199,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_LE_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            200,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_GT_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            202,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_GE_S as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            203,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_GT_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            204,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_GE_U as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            205,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_CLZ as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            207,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_CTZ as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            208,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_POPCNT as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            209,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_EQZ as u8];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(3)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &3,
                &size_of::<[u8; 3]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_MACRO_GEN_TEST_INT64_OPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_int64_ops_test_test_info() {
    *WASM_MACRO_GEN_TEST_INT64_OPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestInt64OpsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int64Ops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    179,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                179,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                179,
            ),
            UniquePtrWasmMacroGenTestInt64OpsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestInt64OpsTest>>(
                    TestFactoryImplVtable::<WasmMacroGenTestInt64OpsTest>::new_wasm_macro_gen_test_int64_ops_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestInt64OpsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_INT64_OPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestInt64OpsTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestInt64OpsTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestInt64OpsTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestInt64OpsTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestInt64OpsTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestInt64OpsTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestInt64OpsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_INT64_OPS_TEST_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTestInt64OpsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTestInt64OpsTestVtable {
            destroy: WasmMacroGenTestInt64OpsTest::destroy,
            delete: |p0| unsafe {
                WasmMacroGenTestInt64OpsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmMacroGenTestInt64OpsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestFloat32OpsTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestFloat32OpsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F32_ADD as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            215,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F32_SUB as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            216,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F32_MUL as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            217,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F32_DIV as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            218,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F32_MIN as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            219,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F32_MAX as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            220,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F32_COPY_SIGN as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            221,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_ABS as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            223,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_NEG as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            224,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_CEIL as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            225,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_FLOOR as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            226,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_TRUNC as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            227,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_NEAREST_INT as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            228,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_SQRT as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            229,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F32_EQ as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            231,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F32_LT as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            232,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F32_LE as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            233,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F32_GT as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            234,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let code: [u8; 5] = [
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_F32_GE as u8,
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(5)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &5,
                &size_of::<[u8; 5]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_MACRO_GEN_TEST_FLOAT32_OPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_float32_ops_test_test_info() {
    *WASM_MACRO_GEN_TEST_FLOAT32_OPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestFloat32OpsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Float32Ops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    214,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                214,
            ),
            UniquePtrWasmMacroGenTestFloat32OpsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestFloat32OpsTest>>(
                    TestFactoryImplVtable::<WasmMacroGenTestFloat32OpsTest>::new_wasm_macro_gen_test_float32_ops_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestFloat32OpsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_FLOAT32_OPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestFloat32OpsTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestFloat32OpsTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestFloat32OpsTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestFloat32OpsTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestFloat32OpsTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestFloat32OpsTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestFloat32OpsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_FLOAT32_OPS_TEST_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTestFloat32OpsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTestFloat32OpsTestVtable {
            destroy: WasmMacroGenTestFloat32OpsTest::destroy,
            delete: |p0| unsafe {
                WasmMacroGenTestFloat32OpsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmMacroGenTestFloat32OpsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestFloat64OpsTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestFloat64OpsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F64_ADD as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            239,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F64_SUB as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            240,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F64_MUL as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            241,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F64_DIV as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            242,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F64_MIN as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            243,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F64_MAX as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            244,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F64_COPY_SIGN as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            245,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_ABS as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            247,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_NEG as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            248,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_CEIL as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            249,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_FLOOR as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            250,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_TRUNC as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            251,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_NEAREST_INT as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            252,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_SQRT as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            253,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F64_EQ as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            255,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F64_LT as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            256,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F64_LE as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            257,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_F64_GT as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            258,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let code: [u8; 5] = [
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_F64_GE as u8,
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(5)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &5,
                &size_of::<[u8; 5]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_MACRO_GEN_TEST_FLOAT64_OPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_float64_ops_test_test_info() {
    *WASM_MACRO_GEN_TEST_FLOAT64_OPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestFloat64OpsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Float64Ops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    238,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                238,
            ),
            UniquePtrWasmMacroGenTestFloat64OpsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestFloat64OpsTest>>(
                    TestFactoryImplVtable::<WasmMacroGenTestFloat64OpsTest>::new_wasm_macro_gen_test_float64_ops_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestFloat64OpsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_FLOAT64_OPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestFloat64OpsTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestFloat64OpsTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestFloat64OpsTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestFloat64OpsTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestFloat64OpsTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestFloat64OpsTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestFloat64OpsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_FLOAT64_OPS_TEST_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTestFloat64OpsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTestFloat64OpsTestVtable {
            destroy: WasmMacroGenTestFloat64OpsTest::destroy,
            delete: |p0| unsafe {
                WasmMacroGenTestFloat64OpsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmMacroGenTestFloat64OpsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestConversionsTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestConversionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_S_CONVERT_F32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            263,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_S_CONVERT_F64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            264,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_U_CONVERT_F32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            265,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_U_CONVERT_F64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            266,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_CONVERT_I64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            267,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_S_CONVERT_F32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            268,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_S_CONVERT_F64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            269,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_U_CONVERT_F32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            270,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_U_CONVERT_F64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            271,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_S_CONVERT_I32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            272,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_U_CONVERT_I32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            273,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_S_CONVERT_I32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            274,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_U_CONVERT_I32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            275,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_S_CONVERT_I64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            276,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_U_CONVERT_I64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            277,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_CONVERT_F64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            278,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_REINTERPRET_I32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            279,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_S_CONVERT_I32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            280,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_U_CONVERT_I32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            281,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_S_CONVERT_I64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            282,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_U_CONVERT_I64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            283,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_CONVERT_F32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            284,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        let code: [u8; 3] = [EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_REINTERPRET_I64 as u8];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"static_cast<size_t>(3)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &3,
                &size_of::<[u8; 3]>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_MACRO_GEN_TEST_CONVERSIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_conversions_test_test_info() {
    *WASM_MACRO_GEN_TEST_CONVERSIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestConversionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Conversions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    262,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                262,
            ),
            UniquePtrWasmMacroGenTestConversionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestConversionsTest>>(
                    TestFactoryImplVtable::<WasmMacroGenTestConversionsTest>::new_wasm_macro_gen_test_conversions_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestConversionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_CONVERSIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestConversionsTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestConversionsTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestConversionsTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestConversionsTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestConversionsTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestConversionsTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestConversionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_CONVERSIONS_TEST_VTABLE: rt::Const<
    (rt::VTable<WasmMacroGenTestConversionsTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTestConversionsTestVtable {
        destroy: WasmMacroGenTestConversionsTest::destroy,
        delete: |p0| unsafe {
            WasmMacroGenTestConversionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmMacroGenTestConversionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static MEM_TYPES: rt::Const<[MachineType; 10]> = rt::Const::new([
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Uint64 },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestLoadsAndStoresTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestLoadsAndStoresTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(MEM_TYPES.p()) {
            {
                let code: [u8; 5] = [
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    load_store_opcode_of(*(MEM_TYPES.p() as *const MachineType).add(i), false) as u8,
                    0,
                    0,
                ];
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"static_cast<size_t>(5)".as_ptr(),
                        c"sizeof(code)".as_ptr(),
                        &5,
                        &size_of::<[u8; 5]>(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                                296,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            i += 1;
        }
        let mut i: usize = 0;
        while i < rt::len(MEM_TYPES.p()) {
            {
                let code: [u8; 7] = [
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    0,
                    load_store_opcode_of(*(MEM_TYPES.p() as *const MachineType).add(i), true) as u8,
                    0,
                    0,
                ];
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"static_cast<size_t>(7)".as_ptr(),
                        c"sizeof(code)".as_ptr(),
                        &7,
                        &size_of::<[u8; 7]>(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                                299,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            i += 1;
        }
    }
}

pub static WASM_MACRO_GEN_TEST_LOADS_AND_STORES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_loads_and_stores_test_test_info() {
    *WASM_MACRO_GEN_TEST_LOADS_AND_STORES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestLoadsAndStoresTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoadsAndStores".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                294,
            ),
            UniquePtrWasmMacroGenTestLoadsAndStoresTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestLoadsAndStoresTest>>(TestFactoryImplVtable::<WasmMacroGenTestLoadsAndStoresTest>::new_wasm_macro_gen_test_loads_and_stores_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestLoadsAndStoresTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_LOADS_AND_STORES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestLoadsAndStoresTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestLoadsAndStoresTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestLoadsAndStoresTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestLoadsAndStoresTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestLoadsAndStoresTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestLoadsAndStoresTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestLoadsAndStoresTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_LOADS_AND_STORES_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmMacroGenTestLoadsAndStoresTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTestLoadsAndStoresTestVtable {
        destroy: WasmMacroGenTestLoadsAndStoresTest::destroy,
        delete: |p0| unsafe {
            WasmMacroGenTestLoadsAndStoresTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmMacroGenTestLoadsAndStoresTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestLoadsAndStoresWithOffsetTest {
    pub base: WasmMacroGenTest,
}

impl WasmMacroGenTestLoadsAndStoresWithOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(MEM_TYPES.p()) {
            {
                let code: [u8; 5] = [
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    load_store_opcode_of(*(MEM_TYPES.p() as *const MachineType).add(i), false) as u8,
                    0,
                    11,
                ];
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"static_cast<size_t>(5)".as_ptr(),
                        c"sizeof(code)".as_ptr(),
                        &5,
                        &size_of::<[u8; 5]>(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                                305,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            i += 1;
        }
        let mut i: usize = 0;
        while i < rt::len(MEM_TYPES.p()) {
            {
                let code: [u8; 7] = [
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    0,
                    load_store_opcode_of(*(MEM_TYPES.p() as *const MachineType).add(i), true) as u8,
                    0,
                    13,
                ];
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"static_cast<size_t>(7)".as_ptr(),
                        c"sizeof(code)".as_ptr(),
                        &7,
                        &size_of::<[u8; 7]>(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                                309,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            i += 1;
        }
    }
}

pub static WASM_MACRO_GEN_TEST_LOADS_AND_STORES_WITH_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_loads_and_stores_with_offset_test_test_info() {
    *WASM_MACRO_GEN_TEST_LOADS_AND_STORES_WITH_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmMacroGenTestLoadsAndStoresWithOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoadsAndStoresWithOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                303,
            ),
            UniquePtrWasmMacroGenTestLoadsAndStoresWithOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmMacroGenTestLoadsAndStoresWithOffsetTest>>(TestFactoryImplVtable::<WasmMacroGenTestLoadsAndStoresWithOffsetTest>::new_wasm_macro_gen_test_loads_and_stores_with_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTestLoadsAndStoresWithOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmMacroGenTest::construct(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_MACRO_GEN_TEST_LOADS_AND_STORES_WITH_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmMacroGenTest::destroy(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestLoadsAndStoresWithOffsetTestVtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTestLoadsAndStoresWithOffsetTest),
    pub delete: unsafe fn(*mut WasmMacroGenTestLoadsAndStoresWithOffsetTest),
    pub set_up: unsafe fn(*mut WasmMacroGenTestLoadsAndStoresWithOffsetTest),
    pub tear_down: unsafe fn(*mut WasmMacroGenTestLoadsAndStoresWithOffsetTest),
    pub test_body: unsafe fn(*mut WasmMacroGenTestLoadsAndStoresWithOffsetTest),
    pub setup: unsafe fn(*mut WasmMacroGenTestLoadsAndStoresWithOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MACRO_GEN_TEST_LOADS_AND_STORES_WITH_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmMacroGenTestLoadsAndStoresWithOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTestLoadsAndStoresWithOffsetTestVtable {
        destroy: WasmMacroGenTestLoadsAndStoresWithOffsetTest::destroy,
        delete: |p0| unsafe {
            WasmMacroGenTestLoadsAndStoresWithOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmMacroGenTestLoadsAndStoresWithOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
