// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-macro-gen-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrWasmMacroGenTestBrTableTest, UniquePtrWasmMacroGenTestCallFunctionTest,
    UniquePtrWasmMacroGenTestCallIndirectTest, UniquePtrWasmMacroGenTestConstantsTest,
    UniquePtrWasmMacroGenTestConversionsTest, UniquePtrWasmMacroGenTestExpressionsTest,
    UniquePtrWasmMacroGenTestFloat32OpsTest, UniquePtrWasmMacroGenTestFloat64OpsTest,
    UniquePtrWasmMacroGenTestInt32OpsTest, UniquePtrWasmMacroGenTestInt64OpsTest,
    UniquePtrWasmMacroGenTestLoadsAndStoresTest, UniquePtrWasmMacroGenTestLoadsAndStoresWithOffsetTest,
    UniquePtrWasmMacroGenTestMacroStatementsTest, UniquePtrWasmMacroGenTestStatementsTest, allocator, make_unique,
};
use crate::lib::string::string;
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
    EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_I32_ADD, EXPR_I32_AND, EXPR_I32_CLZ, EXPR_I32_CONST, EXPR_I32_CONVERT_I64,
    EXPR_I32_CTZ, EXPR_I32_DIV_S, EXPR_I32_DIV_U, EXPR_I32_EQ, EXPR_I32_EQZ, EXPR_I32_GE_S, EXPR_I32_GE_U,
    EXPR_I32_GT_S, EXPR_I32_GT_U, EXPR_I32_IOR, EXPR_I32_LE_S, EXPR_I32_LE_U, EXPR_I32_LT_S, EXPR_I32_LT_U,
    EXPR_I32_MUL, EXPR_I32_POPCNT, EXPR_I32_REM_S, EXPR_I32_REM_U, EXPR_I32_ROL, EXPR_I32_ROR, EXPR_I32_SHL,
    EXPR_I32_SHR_S, EXPR_I32_SHR_U, EXPR_I32_SUB, EXPR_I32_S_CONVERT_F32, EXPR_I32_S_CONVERT_F64,
    EXPR_I32_U_CONVERT_F32, EXPR_I32_U_CONVERT_F64, EXPR_I32_XOR, EXPR_I64_ADD, EXPR_I64_AND, EXPR_I64_CLZ,
    EXPR_I64_CONST, EXPR_I64_CTZ, EXPR_I64_DIV_S, EXPR_I64_DIV_U, EXPR_I64_EQ, EXPR_I64_EQZ, EXPR_I64_GE_S,
    EXPR_I64_GE_U, EXPR_I64_GT_S, EXPR_I64_GT_U, EXPR_I64_IOR, EXPR_I64_LE_S, EXPR_I64_LE_U, EXPR_I64_LT_S,
    EXPR_I64_LT_U, EXPR_I64_MUL, EXPR_I64_POPCNT, EXPR_I64_REM_S, EXPR_I64_REM_U, EXPR_I64_ROL, EXPR_I64_ROR,
    EXPR_I64_SHL, EXPR_I64_SHR_S, EXPR_I64_SHR_U, EXPR_I64_SUB, EXPR_I64_S_CONVERT_F32, EXPR_I64_S_CONVERT_F64,
    EXPR_I64_S_CONVERT_I32, EXPR_I64_U_CONVERT_F32, EXPR_I64_U_CONVERT_F64, EXPR_I64_U_CONVERT_I32, EXPR_I64_XOR,
    EXPR_IF, EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOCAL_TEE, EXPR_LOOP, EXPR_NOP, EXPR_RETURN, EXPR_SELECT,
    EXPR_UNREACHABLE,
};
use crate::test_::common::wasm::wasm_macro_gen::{br_target, load_store_opcode_of, to_byte};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_macro_gen_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest {
    pub base: TestWithZone,
}

rt::derives!(WasmMacroGenTest, base: TestWithZone);

impl WasmMacroGenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmMacroGenTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

macro_rules! expect_size {
    ($size:expr, $a:expr, $a_2:expr, $a_3:expr, $n:literal) => {
        {
            let code: [u8; 5] = [$a, $a_2, $a, $a_2, $a_3];
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(5)".p(), c"sizeof(code)".p(), Ptr::to(&mut $size), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($size:expr, $a:expr, $a_2:expr, $n:literal) => {
        {
            let code: [u8; 2] = [$a, $a_2];
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(2)".p(), c"sizeof(code)".p(), Ptr::to(&mut $size), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($size:expr, $a:expr, $a_2:expr, $a_3:expr, $a_4:expr, $a_5:expr, $n:literal) => {
        {
            let code: [u8; 5] = [$a, $a_2, $a_3, $a_4, $a_5];
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(5)".p(), c"sizeof(code)".p(), Ptr::to(&mut $size), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($size:expr, $a:expr, $a_2:expr, $a_3:expr, $a_4:expr, $n:literal) => {
        {
            let code: [u8; 4] = [$a, $a_2, $a_3, $a_4];
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(4)".p(), c"sizeof(code)".p(), Ptr::to(&mut $size), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($size:expr, $a:expr, $a_2:expr, $a_3:expr, $a_4:expr, $a_5:expr, $a_6:expr, $n:literal) => {
        {
            let code: [u8; 6] = [$a, $a_2, $a_3, $a_4, $a_5, $a_6];
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(6)".p(), c"sizeof(code)".p(), Ptr::to(&mut $size), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($size:expr, $a:expr, $n:literal) => {
        {
            let code: [u8; 1] = [$a];
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(1)".p(), c"sizeof(code)".p(), Ptr::to(&mut $size), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
pub(crate) use expect_size;

macro_rules! expect_size_2 {
    ($size:expr, $a:expr, $a_2:expr, $a_3:expr, $n:literal) => {
        {
            let code: [u8; 3] = [$a, $a_2, $a_3];
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(3)".p(), c"sizeof(code)".p(), Ptr::to(&mut $size), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($size:expr, $a:expr, $a_2:expr, $a_3:expr, $a_4:expr, $n:literal) => {
        {
            let code: [u8; 5] = [$a, $a_2, $a_3, $a_3, $a_4];
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(5)".p(), c"sizeof(code)".p(), Ptr::to(&mut $size), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
pub(crate) use expect_size_2;

macro_rules! expect_size_3 {
    ($size:expr, $a:expr, $a_2:expr, $a_3:expr, $n:literal) => {
        let code: [u8; 3] = [$a, $a_2, $a_3];
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(3)".p(), c"sizeof(code)".p(), Ptr::to(&mut $size), Ptr::to(&mut rt::len(code.p()))));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
    ($size:expr, $a:expr, $a_2:expr, $a_3:expr, $a_4:expr, $n:literal) => {
        {
            let code: [u8; 5] = [$a, $a_2, $a_3, $a_4, $a_4];
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(5)".p(), c"sizeof(code)".p(), Ptr::to(&mut $size), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
pub(crate) use expect_size_3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestConstantsTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestConstantsTest, base: WasmMacroGenTest);

impl WasmMacroGenTestConstantsTest {
    pub unsafe fn test_body(&self) {
        expect_size!(2, EXPR_I32_CONST as u8, 1 & (1u8 << 7).wrapping_sub(1), 23);
        expect_size!(2, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), 24);
        expect_size!(2, EXPR_I32_CONST as u8, 234 & (1u8 << 7).wrapping_sub(1), 26);
        expect_size!(2, EXPR_I32_CONST as u8, 54 & (1u8 << 7).wrapping_sub(1), 27);
        expect_size!(2, EXPR_I32_CONST as u8, 1 & (1u8 << 7).wrapping_sub(1), 29);
        expect_size_2!(
            3,
            EXPR_I32_CONST as u8,
            (200 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((200i32 >> 7) & ((1 << 7) - 1)) as u8,
            30
        );
        expect_size!(
            4,
            EXPR_I32_CONST as u8,
            (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((10000i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            ((10000i32 >> 14) & ((1 << 7) - 1)) as u8,
            31
        );
        expect_size!(
            5,
            EXPR_I32_CONST as u8,
            (186 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((-9828934i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((-9828934i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            ((-9828934i32 >> 21) & ((1 << 7) - 1)) as u8,
            32
        );
        expect_size!(
            6,
            EXPR_I32_CONST as u8,
            (58 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((-1119828934i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((-1119828934i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((-1119828934i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((-1119828934i32 >> 28) & ((1 << 7) - 1)) as u8,
            33
        );
        expect_size!(2, EXPR_I64_CONST as u8, 1 & (1u8 << 7).wrapping_sub(1), 35);
        expect_size_2!(
            3,
            EXPR_I64_CONST as u8,
            (44 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            ((300isize >> 7) & ((1 << 7) - 1)) as u8,
            36
        );
        expect_size!(
            4,
            EXPR_I64_CONST as u8,
            (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((10000isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            ((10000isize >> 14) & ((1 << 7) - 1)) as u8,
            37
        );
        expect_size!(
            5,
            EXPR_I64_CONST as u8,
            (186 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((-9828934isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((-9828934isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            ((-9828934isize >> 21) & ((1 << 7) - 1)) as u8,
            38
        );
        expect_size!(
            6,
            EXPR_I64_CONST as u8,
            (58 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((-1119828934isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((-1119828934isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((-1119828934isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((-1119828934isize >> 28) & ((1 << 7) - 1)) as u8,
            39
        );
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
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(10)".p(), c"sizeof(code)".p(), Ptr::to(&mut 10), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        40,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_size!(
            5,
            EXPR_F32_CONST as u8,
            bit_cast::<i32, f32>(Ptr::to(&mut 1.0)) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 1.0)) >> 8) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 1.0)) >> 16) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 1.0)) >> 24) as u8,
            42
        );
        expect_size!(
            5,
            EXPR_F32_CONST as u8,
            bit_cast::<i32, f32>(Ptr::to(&mut 10000.0)) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 10000.0)) >> 8) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 10000.0)) >> 16) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 10000.0)) >> 24) as u8,
            43
        );
        expect_size!(
            5,
            EXPR_F32_CONST as u8,
            bit_cast::<i32, f32>(Ptr::to(&mut -9828934.0)) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut -9828934.0)) >> 8) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut -9828934.0)) >> 16) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut -9828934.0)) >> 24) as u8,
            44
        );
        {
            let code: [u8; 9] = [
                EXPR_F64_CONST as u8,
                bit_cast::<usize, f64>(Ptr::to(&mut 1.5)) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 1.5)) >> 8) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 1.5)) >> 16) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 1.5)) >> 24) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 1.5)) >> 32) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 1.5)) >> 40) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 1.5)) >> 48) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 1.5)) >> 56) as u8,
            ];
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(9)".p(), c"sizeof(code)".p(), Ptr::to(&mut 9), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        46,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let code: [u8; 9] = [
                EXPR_F64_CONST as u8,
                bit_cast::<usize, f64>(Ptr::to(&mut 10200.0)) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 10200.0)) >> 8) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 10200.0)) >> 16) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 10200.0)) >> 24) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 10200.0)) >> 32) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 10200.0)) >> 40) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 10200.0)) >> 48) as u8,
                (bit_cast::<usize, f64>(Ptr::to(&mut 10200.0)) >> 56) as u8,
            ];
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(9)".p(), c"sizeof(code)".p(), Ptr::to(&mut 9), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        47,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let code: [u8; 9] = [
            EXPR_F64_CONST as u8,
            bit_cast::<usize, f64>(Ptr::to(&mut -9818934.0)) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut -9818934.0)) >> 8) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut -9818934.0)) >> 16) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut -9818934.0)) >> 24) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut -9818934.0)) >> 32) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut -9818934.0)) >> 40) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut -9818934.0)) >> 48) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut -9818934.0)) >> 56) as u8,
        ];
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(9)".p(), c"sizeof(code)".p(), Ptr::to(&mut 9), Ptr::to(&mut rt::len(code.p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                    48,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Constants".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    22,
                ))
                .0,
            ),
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                22,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                22,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestConstantsTest>(
                    TestFactoryImpl::<WasmMacroGenTestConstantsTest>::new_wasm_macro_gen_test_constants_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmMacroGenTestConstantsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_CONSTANTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmMacroGenTestConstantsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestStatementsTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestStatementsTest, base: WasmMacroGenTest);

impl WasmMacroGenTestStatementsTest {
    pub unsafe fn test_body(&self) {
        expect_size!(1, EXPR_NOP as u8, 52);
        expect_size!(1, EXPR_END as u8, 53);
        expect_size!(4, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_LOCAL_SET as u8, 0, 55);
        expect_size!(4, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_GLOBAL_SET as u8, 0, 57);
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
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(7)".p(), c"sizeof(code)".p(), Ptr::to(&mut 7), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        59,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_size!(
            6,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_IF as u8,
            VOID_CODE,
            EXPR_NOP as u8,
            EXPR_END as u8,
            61
        );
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
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(8)".p(), c"sizeof(code)".p(), Ptr::to(&mut 8), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        63,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_size_2!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_NOP as u8, EXPR_SELECT as u8, 65);
        expect_size!(2, EXPR_BR as u8, 0, 67);
        expect_size!(4, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_BR_IF as u8, 0, 68);
        expect_size!(4, EXPR_BLOCK as u8, VOID_CODE, EXPR_NOP as u8, EXPR_END as u8, 70);
        expect_size_2!(5, EXPR_BLOCK as u8, VOID_CODE, EXPR_NOP as u8, EXPR_END as u8, 71);
        {
            let code: [u8; 6] =
                [EXPR_BLOCK as u8, VOID_CODE, EXPR_NOP as u8, EXPR_NOP as u8, EXPR_NOP as u8, EXPR_END as u8];
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(6)".p(), c"sizeof(code)".p(), Ptr::to(&mut 6), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        72,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_size!(5, EXPR_LOOP as u8, VOID_CODE, EXPR_BR as u8, 0, EXPR_END as u8, 74);
        expect_size!(4, EXPR_LOOP as u8, VOID_CODE, EXPR_NOP as u8, EXPR_END as u8, 76);
        expect_size_2!(5, EXPR_LOOP as u8, VOID_CODE, EXPR_NOP as u8, EXPR_END as u8, 77);
        {
            let code: [u8; 6] =
                [EXPR_LOOP as u8, VOID_CODE, EXPR_NOP as u8, EXPR_NOP as u8, EXPR_NOP as u8, EXPR_END as u8];
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(6)".p(), c"sizeof(code)".p(), Ptr::to(&mut 6), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        78,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_size!(5, EXPR_LOOP as u8, VOID_CODE, EXPR_BR as u8, 0, EXPR_END as u8, 79);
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
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(7)".p(), c"sizeof(code)".p(), Ptr::to(&mut 7), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        80,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_size!(1, EXPR_RETURN as u8, 82);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_RETURN as u8, 83);
        let code: [u8; 1] = [EXPR_UNREACHABLE as u8];
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(1)".p(), c"sizeof(code)".p(), Ptr::to(&mut 1), Ptr::to(&mut rt::len(code.p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                    85,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_MACRO_GEN_TEST_STATEMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_statements_test_test_info() {
    *WASM_MACRO_GEN_TEST_STATEMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Statements".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    51,
                ))
                .0,
            ),
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                51,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                51,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestStatementsTest>(
                    TestFactoryImpl::<WasmMacroGenTestStatementsTest>::new_wasm_macro_gen_test_statements_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmMacroGenTestStatementsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_STATEMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmMacroGenTestStatementsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestMacroStatementsTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestMacroStatementsTest, base: WasmMacroGenTest);

impl WasmMacroGenTestMacroStatementsTest {
    pub unsafe fn test_body(&self) {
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
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(11)".p(), c"sizeof(code)".p(), Ptr::to(&mut 11), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        89,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let code: [u8; 7] =
                [EXPR_LOCAL_GET as u8, 0, EXPR_I32_CONST as u8, 1, EXPR_I32_ADD as u8, EXPR_LOCAL_TEE as u8, 0];
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(7)".p(), c"sizeof(code)".p(), Ptr::to(&mut 7), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        90,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let code: [u8; 7] =
                [EXPR_LOCAL_GET as u8, 0, EXPR_I32_CONST as u8, 3, EXPR_I32_ADD as u8, EXPR_LOCAL_SET as u8, 0];
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(7)".p(), c"sizeof(code)".p(), Ptr::to(&mut 7), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        91,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let code: [u8; 2] = [EXPR_BR as u8, 0];
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(2)".p(), c"sizeof(code)".p(), Ptr::to(&mut 2), Ptr::to(&mut rt::len(code.p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                    93,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_MACRO_GEN_TEST_MACRO_STATEMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_macro_statements_test_test_info() {
    *WASM_MACRO_GEN_TEST_MACRO_STATEMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0), c"MacroStatements".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 88)).0), get_type_id_wasm_macro_gen_test(), SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), 88), SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), 88), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestMacroStatementsTest>(TestFactoryImpl::<WasmMacroGenTestMacroStatementsTest>::new_wasm_macro_gen_test_macro_statements_test())).0).release().cast())
    };
}

impl WasmMacroGenTestMacroStatementsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_MACRO_STATEMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmMacroGenTestMacroStatementsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestBrTableTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestBrTableTest, base: WasmMacroGenTest);

impl WasmMacroGenTestBrTableTest {
    pub unsafe fn test_body(&self) {
        {
            let code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_BR_TABLE as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                br_target!(),
            ];
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(5)".p(), c"sizeof(code)".p(), Ptr::to(&mut 5), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        97,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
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
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(6)".p(), c"sizeof(code)".p(), Ptr::to(&mut 6), Ptr::to(&mut rt::len(code.p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                    98,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_MACRO_GEN_TEST_BR_TABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_br_table_test_test_info() {
    *WASM_MACRO_GEN_TEST_BR_TABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BrTable".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    96,
                ))
                .0,
            ),
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                96,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                96,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestBrTableTest>(
                    TestFactoryImpl::<WasmMacroGenTestBrTableTest>::new_wasm_macro_gen_test_br_table_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmMacroGenTestBrTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_BR_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmMacroGenTestBrTableTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestExpressionsTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestExpressionsTest, base: WasmMacroGenTest);

impl WasmMacroGenTestExpressionsTest {
    pub unsafe fn test_body(&self) {
        expect_size!(2, EXPR_LOCAL_GET as u8, 0, 102);
        expect_size!(2, EXPR_LOCAL_GET as u8, 1, 103);
        expect_size!(2, EXPR_LOCAL_GET as u8, 12, 104);
        expect_size!(2, EXPR_GLOBAL_GET as u8, 0, 105);
        expect_size!(2, EXPR_GLOBAL_GET as u8, 1, 106);
        expect_size!(2, EXPR_GLOBAL_GET as u8, 12, 107);
        expect_size_3!(
            5,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            load_store_opcode_of(MachineType::Int32(), false) as u8,
            0,
            108
        );
        expect_size_3!(
            5,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            load_store_opcode_of(MachineType::Float64(), false) as u8,
            0,
            109
        );
        expect_size_3!(
            5,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            load_store_opcode_of(MachineType::Float32(), false) as u8,
            0,
            110
        );
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_EQZ as u8, 112);
        expect_size!(4, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_BR as u8, 1, 114);
        {
            let code: [u8; 6] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_BR_IF as u8,
                1,
            ];
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(6)".p(), c"sizeof(code)".p(), Ptr::to(&mut 6), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        115,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_size!(
            5,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_END as u8,
            117
        );
        expect_size!(
            6,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_NOP as u8,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_END as u8,
            118
        );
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
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(7)".p(), c"sizeof(code)".p(), Ptr::to(&mut 7), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        119,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_size!(
            5,
            EXPR_LOOP as u8,
            VOID_CODE,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_END as u8,
            121
        );
        expect_size!(
            6,
            EXPR_LOOP as u8,
            VOID_CODE,
            EXPR_NOP as u8,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_END as u8,
            122
        );
        let code: [u8; 7] = [
            EXPR_LOOP as u8,
            VOID_CODE,
            EXPR_NOP as u8,
            EXPR_NOP as u8,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_END as u8,
        ];
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(7)".p(), c"sizeof(code)".p(), Ptr::to(&mut 7), Ptr::to(&mut rt::len(code.p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                    123,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_MACRO_GEN_TEST_EXPRESSIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_expressions_test_test_info() {
    *WASM_MACRO_GEN_TEST_EXPRESSIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Expressions".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    101,
                ))
                .0,
            ),
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                101,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                101,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestExpressionsTest>(
                    TestFactoryImpl::<WasmMacroGenTestExpressionsTest>::new_wasm_macro_gen_test_expressions_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmMacroGenTestExpressionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_EXPRESSIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmMacroGenTestExpressionsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestCallFunctionTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestCallFunctionTest, base: WasmMacroGenTest);

impl WasmMacroGenTestCallFunctionTest {
    pub unsafe fn test_body(&self) {
        expect_size!(2, EXPR_CALL_FUNCTION as u8, 0, 127);
        expect_size!(2, EXPR_CALL_FUNCTION as u8, 1, 128);
        expect_size!(2, EXPR_CALL_FUNCTION as u8, 11, 129);
        expect_size!(4, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_CALL_FUNCTION as u8, 0, 131);
        let code: [u8; 6] = [
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_CALL_FUNCTION as u8,
            1,
        ];
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(6)".p(), c"sizeof(code)".p(), Ptr::to(&mut 6), Ptr::to(&mut rt::len(code.p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                    132,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_MACRO_GEN_TEST_CALL_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_call_function_test_test_info() {
    *WASM_MACRO_GEN_TEST_CALL_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CallFunction".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    126,
                ))
                .0,
            ),
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                126,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                126,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestCallFunctionTest>(
                    TestFactoryImpl::<WasmMacroGenTestCallFunctionTest>::new_wasm_macro_gen_test_call_function_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmMacroGenTestCallFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_CALL_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmMacroGenTestCallFunctionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestCallIndirectTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestCallIndirectTest, base: WasmMacroGenTest);

impl WasmMacroGenTestCallIndirectTest {
    pub unsafe fn test_body(&self) {
        expect_size!(
            5,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_CALL_INDIRECT as u8,
            to_byte(0),
            0,
            136
        );
        expect_size!(
            5,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_CALL_INDIRECT as u8,
            to_byte(1),
            0,
            137
        );
        expect_size!(
            5,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_CALL_INDIRECT as u8,
            to_byte(11),
            0,
            138
        );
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
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(7)".p(), c"sizeof(code)".p(), Ptr::to(&mut 7), Ptr::to(&mut rt::len(code.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                        140,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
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
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(9)".p(), c"sizeof(code)".p(), Ptr::to(&mut 9), Ptr::to(&mut rt::len(code.p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                    141,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_MACRO_GEN_TEST_CALL_INDIRECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_call_indirect_test_test_info() {
    *WASM_MACRO_GEN_TEST_CALL_INDIRECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CallIndirect".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    135,
                ))
                .0,
            ),
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                135,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                135,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestCallIndirectTest>(
                    TestFactoryImpl::<WasmMacroGenTestCallIndirectTest>::new_wasm_macro_gen_test_call_indirect_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmMacroGenTestCallIndirectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_CALL_INDIRECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmMacroGenTestCallIndirectTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestInt32OpsTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestInt32OpsTest, base: WasmMacroGenTest);

impl WasmMacroGenTestInt32OpsTest {
    pub unsafe fn test_body(&self) {
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_ADD as u8, 145);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_SUB as u8, 146);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_MUL as u8, 147);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_DIV_S as u8, 148);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_DIV_U as u8, 149);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_REM_S as u8, 150);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_REM_U as u8, 151);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_AND as u8, 152);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_IOR as u8, 153);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_XOR as u8, 154);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_SHL as u8, 155);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_SHR_U as u8, 156);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_SHR_S as u8, 157);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_ROR as u8, 158);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_ROL as u8, 159);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_EQ as u8, 160);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_LT_S as u8, 162);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_LE_S as u8, 163);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_LT_U as u8, 164);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_LE_U as u8, 165);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_GT_S as u8, 167);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_GE_S as u8, 168);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_GT_U as u8, 169);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_GE_U as u8, 170);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_CLZ as u8, 172);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_CTZ as u8, 173);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_POPCNT as u8, 174);
        expect_size_3!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_EQZ as u8, 176);
    }
}

pub static WASM_MACRO_GEN_TEST_INT32_OPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_int32_ops_test_test_info() {
    *WASM_MACRO_GEN_TEST_INT32_OPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Int32Ops".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    144,
                ))
                .0,
            ),
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                144,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                144,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestInt32OpsTest>(
                    TestFactoryImpl::<WasmMacroGenTestInt32OpsTest>::new_wasm_macro_gen_test_int32_ops_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmMacroGenTestInt32OpsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_INT32_OPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmMacroGenTestInt32OpsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestInt64OpsTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestInt64OpsTest, base: WasmMacroGenTest);

impl WasmMacroGenTestInt64OpsTest {
    pub unsafe fn test_body(&self) {
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_ADD as u8, 180);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_SUB as u8, 181);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_MUL as u8, 182);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_DIV_S as u8, 183);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_DIV_U as u8, 184);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_REM_S as u8, 185);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_REM_U as u8, 186);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_AND as u8, 187);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_IOR as u8, 188);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_XOR as u8, 189);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_SHL as u8, 190);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_SHR_U as u8, 191);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_SHR_S as u8, 192);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_ROR as u8, 193);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_ROL as u8, 194);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_EQ as u8, 195);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_LT_S as u8, 197);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_LE_S as u8, 198);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_LT_U as u8, 199);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_LE_U as u8, 200);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_GT_S as u8, 202);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_GE_S as u8, 203);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_GT_U as u8, 204);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_GE_U as u8, 205);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_CLZ as u8, 207);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_CTZ as u8, 208);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_POPCNT as u8, 209);
        expect_size_3!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_EQZ as u8, 211);
    }
}

pub static WASM_MACRO_GEN_TEST_INT64_OPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_int64_ops_test_test_info() {
    *WASM_MACRO_GEN_TEST_INT64_OPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Int64Ops".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    179,
                ))
                .0,
            ),
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                179,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                179,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestInt64OpsTest>(
                    TestFactoryImpl::<WasmMacroGenTestInt64OpsTest>::new_wasm_macro_gen_test_int64_ops_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmMacroGenTestInt64OpsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_INT64_OPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmMacroGenTestInt64OpsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestFloat32OpsTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestFloat32OpsTest, base: WasmMacroGenTest);

impl WasmMacroGenTestFloat32OpsTest {
    pub unsafe fn test_body(&self) {
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_ADD as u8, 215);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_SUB as u8, 216);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_MUL as u8, 217);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_DIV as u8, 218);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_MIN as u8, 219);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_MAX as u8, 220);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_COPY_SIGN as u8, 221);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_ABS as u8, 223);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_NEG as u8, 224);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_CEIL as u8, 225);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_FLOOR as u8, 226);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_TRUNC as u8, 227);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_NEAREST_INT as u8, 228);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_SQRT as u8, 229);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_EQ as u8, 231);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_LT as u8, 232);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_LE as u8, 233);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_GT as u8, 234);
        let code: [u8; 5] = [
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_F32_GE as u8,
        ];
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(5)".p(), c"sizeof(code)".p(), Ptr::to(&mut 5), Ptr::to(&mut rt::len(code.p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                    235,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_MACRO_GEN_TEST_FLOAT32_OPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_float32_ops_test_test_info() {
    *WASM_MACRO_GEN_TEST_FLOAT32_OPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Float32Ops".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    214,
                ))
                .0,
            ),
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                214,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                214,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestFloat32OpsTest>(
                    TestFactoryImpl::<WasmMacroGenTestFloat32OpsTest>::new_wasm_macro_gen_test_float32_ops_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmMacroGenTestFloat32OpsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_FLOAT32_OPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmMacroGenTestFloat32OpsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestFloat64OpsTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestFloat64OpsTest, base: WasmMacroGenTest);

impl WasmMacroGenTestFloat64OpsTest {
    pub unsafe fn test_body(&self) {
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_ADD as u8, 239);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_SUB as u8, 240);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_MUL as u8, 241);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_DIV as u8, 242);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_MIN as u8, 243);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_MAX as u8, 244);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_COPY_SIGN as u8, 245);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_ABS as u8, 247);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_NEG as u8, 248);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_CEIL as u8, 249);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_FLOOR as u8, 250);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_TRUNC as u8, 251);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_NEAREST_INT as u8, 252);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_SQRT as u8, 253);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_EQ as u8, 255);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_LT as u8, 256);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_LE as u8, 257);
        expect_size!(5, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_GT as u8, 258);
        let code: [u8; 5] = [
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_F64_GE as u8,
        ];
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(5)".p(), c"sizeof(code)".p(), Ptr::to(&mut 5), Ptr::to(&mut rt::len(code.p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                    259,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_MACRO_GEN_TEST_FLOAT64_OPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_float64_ops_test_test_info() {
    *WASM_MACRO_GEN_TEST_FLOAT64_OPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Float64Ops".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    238,
                ))
                .0,
            ),
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                238,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                238,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestFloat64OpsTest>(
                    TestFactoryImpl::<WasmMacroGenTestFloat64OpsTest>::new_wasm_macro_gen_test_float64_ops_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmMacroGenTestFloat64OpsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_FLOAT64_OPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmMacroGenTestFloat64OpsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestConversionsTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestConversionsTest, base: WasmMacroGenTest);

impl WasmMacroGenTestConversionsTest {
    pub unsafe fn test_body(&self) {
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_S_CONVERT_F32 as u8, 263);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_S_CONVERT_F64 as u8, 264);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_U_CONVERT_F32 as u8, 265);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_U_CONVERT_F64 as u8, 266);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_CONVERT_I64 as u8, 267);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_S_CONVERT_F32 as u8, 268);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_S_CONVERT_F64 as u8, 269);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_U_CONVERT_F32 as u8, 270);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_U_CONVERT_F64 as u8, 271);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_S_CONVERT_I32 as u8, 272);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I64_U_CONVERT_I32 as u8, 273);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_S_CONVERT_I32 as u8, 274);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_U_CONVERT_I32 as u8, 275);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_S_CONVERT_I64 as u8, 276);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_U_CONVERT_I64 as u8, 277);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_CONVERT_F64 as u8, 278);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F32_REINTERPRET_I32 as u8, 279);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_S_CONVERT_I32 as u8, 280);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_U_CONVERT_I32 as u8, 281);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_S_CONVERT_I64 as u8, 282);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_U_CONVERT_I64 as u8, 283);
        expect_size_2!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_CONVERT_F32 as u8, 284);
        expect_size_3!(3, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_F64_REINTERPRET_I64 as u8, 285);
    }
}

pub static WASM_MACRO_GEN_TEST_CONVERSIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_conversions_test_test_info() {
    *WASM_MACRO_GEN_TEST_CONVERSIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Conversions".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    262,
                ))
                .0,
            ),
            get_type_id_wasm_macro_gen_test(),
            SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                262,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                262,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestConversionsTest>(
                    TestFactoryImpl::<WasmMacroGenTestConversionsTest>::new_wasm_macro_gen_test_conversions_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmMacroGenTestConversionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_CONVERSIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmMacroGenTestConversionsTestVtable {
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

rt::derives!(WasmMacroGenTestLoadsAndStoresTest, base: WasmMacroGenTest);

impl WasmMacroGenTestLoadsAndStoresTest {
    pub unsafe fn test_body(&self) {
        let mut i: usize = 0;
        while i < rt::len(MEM_TYPES.p()) {
            {
                let code: [u8; 5] = [
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    load_store_opcode_of(*MEM_TYPES.p().cast::<MachineType>().add(i), false) as u8,
                    0,
                    0,
                ];
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(5)".p(), c"sizeof(code)".p(), Ptr::to(&mut 5), Ptr::to(&mut rt::len(code.p()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            296,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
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
                    load_store_opcode_of(*MEM_TYPES.p().cast::<MachineType>().add(i), true) as u8,
                    0,
                    0,
                ];
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(7)".p(), c"sizeof(code)".p(), Ptr::to(&mut 7), Ptr::to(&mut rt::len(code.p()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            299,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i += 1;
        }
    }
}

pub static WASM_MACRO_GEN_TEST_LOADS_AND_STORES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_loads_and_stores_test_test_info() {
    *WASM_MACRO_GEN_TEST_LOADS_AND_STORES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoadsAndStores".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 294)).0), get_type_id_wasm_macro_gen_test(), SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), 294), SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), 294), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestLoadsAndStoresTest>(TestFactoryImpl::<WasmMacroGenTestLoadsAndStoresTest>::new_wasm_macro_gen_test_loads_and_stores_test())).0).release().cast())
    };
}

impl WasmMacroGenTestLoadsAndStoresTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_LOADS_AND_STORES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmMacroGenTestLoadsAndStoresTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTestLoadsAndStoresWithOffsetTest {
    pub base: WasmMacroGenTest,
}

rt::derives!(WasmMacroGenTestLoadsAndStoresWithOffsetTest, base: WasmMacroGenTest);

impl WasmMacroGenTestLoadsAndStoresWithOffsetTest {
    pub unsafe fn test_body(&self) {
        let mut i: usize = 0;
        while i < rt::len(MEM_TYPES.p()) {
            {
                let code: [u8; 5] = [
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    load_store_opcode_of(*MEM_TYPES.p().cast::<MachineType>().add(i), false) as u8,
                    0,
                    11,
                ];
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(5)".p(), c"sizeof(code)".p(), Ptr::to(&mut 5), Ptr::to(&mut rt::len(code.p()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            305,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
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
                    load_store_opcode_of(*MEM_TYPES.p().cast::<MachineType>().add(i), true) as u8,
                    0,
                    13,
                ];
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"static_cast<size_t>(7)".p(), c"sizeof(code)".p(), Ptr::to(&mut 7), Ptr::to(&mut rt::len(code.p()))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(),
                            309,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i += 1;
        }
    }
}

pub static WASM_MACRO_GEN_TEST_LOADS_AND_STORES_WITH_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_macro_gen_test_loads_and_stores_with_offset_test_test_info() {
    *WASM_MACRO_GEN_TEST_LOADS_AND_STORES_WITH_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmMacroGenTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoadsAndStoresWithOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 303)).0), get_type_id_wasm_macro_gen_test(), SuiteApiResolver::<WasmMacroGenTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), 303), SuiteApiResolver::<WasmMacroGenTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".p(), 303), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmMacroGenTestLoadsAndStoresWithOffsetTest>(TestFactoryImpl::<WasmMacroGenTestLoadsAndStoresWithOffsetTest>::new_wasm_macro_gen_test_loads_and_stores_with_offset_test())).0).release().cast())
    };
}

impl WasmMacroGenTestLoadsAndStoresWithOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmMacroGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_MACRO_GEN_TEST_LOADS_AND_STORES_WITH_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmMacroGenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmMacroGenTestLoadsAndStoresWithOffsetTestVtable {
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
