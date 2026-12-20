// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-macro-gen-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5c63_55c63, __Cr_unique_ptr_74e1_774e1, make_unique_T_712, unique_ptr_1a01, unique_ptr_2861,
    unique_ptr_3dc2, unique_ptr_406e, unique_ptr_488a, unique_ptr_737d, unique_ptr_73a2, unique_ptr_7de6,
    unique_ptr_a24d, unique_ptr_bacf, unique_ptr_e6b3, unique_ptr_edc1,
};
use crate::lib::string::basic_string;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::codegen::machine_type::{MachineType, machine_representation, machine_semantic};
use crate::src::wasm::wasm_constants::kVoidCode;
use crate::src::wasm::wasm_opcodes::{
    kExprBlock, kExprBr, kExprBrIf, kExprBrTable, kExprCallFunction, kExprCallIndirect, kExprElse, kExprEnd,
    kExprF32Abs, kExprF32Add, kExprF32Ceil, kExprF32Const, kExprF32ConvertF64, kExprF32CopySign, kExprF32Div,
    kExprF32Eq, kExprF32Floor, kExprF32Ge, kExprF32Gt, kExprF32Le, kExprF32Lt, kExprF32Max, kExprF32Min, kExprF32Mul,
    kExprF32NearestInt, kExprF32Neg, kExprF32ReinterpretI32, kExprF32SConvertI32, kExprF32SConvertI64, kExprF32Sqrt,
    kExprF32Sub, kExprF32Trunc, kExprF32UConvertI32, kExprF32UConvertI64, kExprF64Abs, kExprF64Add, kExprF64Ceil,
    kExprF64Const, kExprF64ConvertF32, kExprF64CopySign, kExprF64Div, kExprF64Eq, kExprF64Floor, kExprF64Ge,
    kExprF64Gt, kExprF64Le, kExprF64Lt, kExprF64Max, kExprF64Min, kExprF64Mul, kExprF64NearestInt, kExprF64Neg,
    kExprF64ReinterpretI64, kExprF64SConvertI32, kExprF64SConvertI64, kExprF64Sqrt, kExprF64Sub, kExprF64Trunc,
    kExprF64UConvertI32, kExprF64UConvertI64, kExprGlobalSet, kExprI32Add, kExprI32And, kExprI32Clz, kExprI32Const,
    kExprI32ConvertI64, kExprI32Ctz, kExprI32DivS, kExprI32DivU, kExprI32Eq, kExprI32Eqz, kExprI32GeS, kExprI32GeU,
    kExprI32GtS, kExprI32GtU, kExprI32Ior, kExprI32LeS, kExprI32LeU, kExprI32LtS, kExprI32LtU, kExprI32Mul,
    kExprI32Popcnt, kExprI32RemS, kExprI32RemU, kExprI32Rol, kExprI32Ror, kExprI32SConvertF32, kExprI32SConvertF64,
    kExprI32Shl, kExprI32ShrS, kExprI32ShrU, kExprI32Sub, kExprI32UConvertF32, kExprI32UConvertF64, kExprI32Xor,
    kExprI64Add, kExprI64And, kExprI64Clz, kExprI64Const, kExprI64Ctz, kExprI64DivS, kExprI64DivU, kExprI64Eq,
    kExprI64Eqz, kExprI64GeS, kExprI64GeU, kExprI64GtS, kExprI64GtU, kExprI64Ior, kExprI64LeS, kExprI64LeU,
    kExprI64LtS, kExprI64LtU, kExprI64Mul, kExprI64Popcnt, kExprI64RemS, kExprI64RemU, kExprI64Rol, kExprI64Ror,
    kExprI64SConvertF32, kExprI64SConvertF64, kExprI64SConvertI32, kExprI64Shl, kExprI64ShrS, kExprI64ShrU,
    kExprI64Sub, kExprI64UConvertF32, kExprI64UConvertF64, kExprI64UConvertI32, kExprI64Xor, kExprIf, kExprLocalGet,
    kExprLocalSet, kExprLoop, kExprNop, kExprReturn, kExprSelect,
};
use crate::test_::common::wasm::wasm_macro_gen::{LoadStoreOpcodeOf, ToByte};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmMacroGenTest;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest),
    pub delete: unsafe fn(*mut WasmMacroGenTest),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest),
    pub Setup: unsafe fn(*mut WasmMacroGenTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTest_vtable {
        destroy: WasmMacroGenTest::dtor,
        delete: |p0| unsafe {
            WasmMacroGenTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmMacroGenTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const WasmMacroGenTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Constants_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Constants_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_Constants_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_Constants_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_Constants_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_Constants_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_Constants_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_Constants_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_Constants_Test_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTest_Constants_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTest_Constants_Test_vtable {
            destroy: WasmMacroGenTest_Constants_Test::dtor,
            delete: |p0| unsafe {
                WasmMacroGenTest_Constants_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmMacroGenTest_Constants_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmMacroGenTest_Constants_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let code: [u8; 2] = [kExprI32Const as u8, 1 & (1u8 << 7).wrapping_sub(1)];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(2)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &2,
                    &size_of::<[u8; 2]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            23,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            let code: [u8; 2] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1)];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(2)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &2,
                    &size_of::<[u8; 2]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            24,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        {
            let code: [u8; 2] = [kExprI32Const as u8, 234 & (1u8 << 7).wrapping_sub(1)];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(2)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &2,
                    &size_of::<[u8; 2]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            26,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        {
            let code: [u8; 2] = [kExprI32Const as u8, 54 & (1u8 << 7).wrapping_sub(1)];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(2)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &2,
                    &size_of::<[u8; 2]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            27,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        {
            let code: [u8; 2] = [kExprI32Const as u8, 1 & (1u8 << 7).wrapping_sub(1)];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(2)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &2,
                    &size_of::<[u8; 2]>(),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            29,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [
                kExprI32Const as u8,
                (200 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((200i32 >> 7) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            30,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        }
        {
            let code: [u8; 4] = [
                kExprI32Const as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10000i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10000i32 >> 14) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            31,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                (186 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((-9828934i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-9828934i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                ((-9828934i32 >> 21) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            32,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        }
        {
            let code: [u8; 6] = [
                kExprI32Const as u8,
                (58 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((-1119828934i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-1119828934i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-1119828934i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((-1119828934i32 >> 28) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(6)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &6,
                    &size_of::<[u8; 6]>(),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            33,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
        {
            let code: [u8; 2] = [kExprI64Const as u8, 1 & (1u8 << 7).wrapping_sub(1)];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(2)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &2,
                    &size_of::<[u8; 2]>(),
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            35,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [
                kExprI64Const as u8,
                (44 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((300isize >> 7) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            36,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
        }
        {
            let code: [u8; 4] = [
                kExprI64Const as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10000isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10000isize >> 14) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            37,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI64Const as u8,
                (186 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((-9828934isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-9828934isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                ((-9828934isize >> 21) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            38,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
        }
        {
            let code: [u8; 6] = [
                kExprI64Const as u8,
                (58 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((-1119828934isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-1119828934isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-1119828934isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((-1119828934isize >> 28) & ((1 << 7) - 1)) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(6)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &6,
                    &size_of::<[u8; 6]>(),
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor(
                            t_42.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            39,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                }
            }
        }
        {
            let code: [u8; 10] = [
                kExprI64Const as u8,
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
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(10)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &10,
                    &size_of::<[u8; 10]>(),
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            40,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&1.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&1.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&1.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&1.0) >> 24) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_46, Message);
                        rt::temp!(t_48, AssertHelper);
                        Message::ctor(t_46.p());
                        let a_47 = t_46.live() as *const Message;
                        AssertHelper::ctor(
                            t_48.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            42,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_48.live(), a_47);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&10000.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&10000.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&10000.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&10000.0) >> 24) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_49, Message);
                        rt::temp!(t_51, AssertHelper);
                        Message::ctor(t_49.p());
                        let a_50 = t_49.live() as *const Message;
                        AssertHelper::ctor(
                            t_51.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            43,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_51.live(), a_50);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&-9828934.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&-9828934.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&-9828934.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&-9828934.0) >> 24) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_52, Message);
                        rt::temp!(t_54, AssertHelper);
                        Message::ctor(t_52.p());
                        let a_53 = t_52.live() as *const Message;
                        AssertHelper::ctor(
                            t_54.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_54.live(), a_53);
                    }
                }
            }
        }
        {
            let code: [u8; 9] = [
                kExprF64Const as u8,
                base_bit_cast_T_144_2b5b3::<f64, usize>(&1.5) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.5) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.5) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.5) >> 24) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.5) >> 32) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.5) >> 40) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.5) >> 48) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.5) >> 56) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(9)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &9,
                    &size_of::<[u8; 9]>(),
                );
                let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_55, Message);
                        rt::temp!(t_57, AssertHelper);
                        Message::ctor(t_55.p());
                        let a_56 = t_55.live() as *const Message;
                        AssertHelper::ctor(
                            t_57.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_57.live(), a_56);
                    }
                }
            }
        }
        {
            let code: [u8; 9] = [
                kExprF64Const as u8,
                base_bit_cast_T_144_2b5b3::<f64, usize>(&10200.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10200.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10200.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10200.0) >> 24) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10200.0) >> 32) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10200.0) >> 40) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10200.0) >> 48) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10200.0) >> 56) as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(9)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &9,
                    &size_of::<[u8; 9]>(),
                );
                let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_58, Message);
                        rt::temp!(t_60, AssertHelper);
                        Message::ctor(t_58.p());
                        let a_59 = t_58.live() as *const Message;
                        AssertHelper::ctor(
                            t_60.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_60.live(), a_59);
                    }
                }
            }
        }
        let code: [u8; 9] = [
            kExprF64Const as u8,
            base_bit_cast_T_144_2b5b3::<f64, usize>(&-9818934.0) as u8,
            (base_bit_cast_T_144_2b5b3::<f64, usize>(&-9818934.0) >> 8) as u8,
            (base_bit_cast_T_144_2b5b3::<f64, usize>(&-9818934.0) >> 16) as u8,
            (base_bit_cast_T_144_2b5b3::<f64, usize>(&-9818934.0) >> 24) as u8,
            (base_bit_cast_T_144_2b5b3::<f64, usize>(&-9818934.0) >> 32) as u8,
            (base_bit_cast_T_144_2b5b3::<f64, usize>(&-9818934.0) >> 40) as u8,
            (base_bit_cast_T_144_2b5b3::<f64, usize>(&-9818934.0) >> 48) as u8,
            (base_bit_cast_T_144_2b5b3::<f64, usize>(&-9818934.0) >> 56) as u8,
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(9)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &9,
                &size_of::<[u8; 9]>(),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_Constants_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_Constants_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_Constants_Test_test_info_() {
    *WasmMacroGenTest_Constants_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_edc1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Constants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                22,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                22,
            ),
            unique_ptr_edc1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_Constants_Test>>(TestFactoryImpl::<
                    WasmMacroGenTest_Constants_Test,
                >::internal_new_a7687(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_Constants_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Statements_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Statements_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_Statements_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_Statements_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_Statements_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_Statements_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_Statements_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_Statements_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_Statements_Test_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTest_Statements_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTest_Statements_Test_vtable {
            destroy: WasmMacroGenTest_Statements_Test::dtor,
            delete: |p0| unsafe {
                WasmMacroGenTest_Statements_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmMacroGenTest_Statements_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmMacroGenTest_Statements_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(1)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &1,
                &size_of::<[u8; 1]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(1)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &1,
                &size_of::<[u8; 1]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let code: [u8; 4] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprLocalSet as u8, 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            55,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        {
            let code: [u8; 4] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprGlobalSet as u8, 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            57,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        {
            let code: [u8; 7] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                0,
                0,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(7)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &7,
                    &size_of::<[u8; 7]>(),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            59,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        {
            let code: [u8; 6] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprIf as u8,
                kVoidCode,
                kExprNop as u8,
                kExprEnd as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(6)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &6,
                    &size_of::<[u8; 6]>(),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            61,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        }
        {
            let code: [u8; 8] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprIf as u8,
                kVoidCode,
                kExprNop as u8,
                kExprElse as u8,
                kExprNop as u8,
                kExprEnd as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(8)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &8,
                    &size_of::<[u8; 8]>(),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            63,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprNop as u8,
                kExprNop as u8,
                kExprSelect as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            65,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let code: [u8; 4] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprBrIf as u8, 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            68,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(4)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &4,
                &size_of::<[u8; 4]>(),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(5)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &5,
                &size_of::<[u8; 5]>(),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(6)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &6,
                &size_of::<[u8; 6]>(),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(5)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &5,
                &size_of::<[u8; 5]>(),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(4)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &4,
                &size_of::<[u8; 4]>(),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(5)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &5,
                &size_of::<[u8; 5]>(),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(6)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &6,
                &size_of::<[u8; 6]>(),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(5)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &5,
                &size_of::<[u8; 5]>(),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        {
            let code: [u8; 7] = [
                kExprLoop as u8,
                kVoidCode,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprBrIf as u8,
                0,
                kExprEnd as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(7)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &7,
                    &size_of::<[u8; 7]>(),
                );
                let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_55, Message);
                        rt::temp!(t_57, AssertHelper);
                        Message::ctor(t_55.p());
                        let a_56 = t_55.live() as *const Message;
                        AssertHelper::ctor(
                            t_57.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            80,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_57.live(), a_56);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(1)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &1,
                &size_of::<[u8; 1]>(),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprReturn as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_61, Message);
                        rt::temp!(t_63, AssertHelper);
                        Message::ctor(t_61.p());
                        let a_62 = t_61.live() as *const Message;
                        AssertHelper::ctor(
                            t_63.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            83,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_63.live(), a_62);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(1)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &1,
                &size_of::<[u8; 1]>(),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_Statements_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_Statements_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_Statements_Test_test_info_() {
    *WasmMacroGenTest_Statements_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_406e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Statements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                51,
            ),
            unique_ptr_406e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_Statements_Test>>(TestFactoryImpl::<
                    WasmMacroGenTest_Statements_Test,
                >::internal_new_b2c82(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_Statements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_MacroStatements_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_MacroStatements_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_MacroStatements_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_MacroStatements_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_MacroStatements_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_MacroStatements_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_MacroStatements_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_MacroStatements_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_MacroStatements_Test_VTABLE: rt::Const<(
    rt::VTable<WasmMacroGenTest_MacroStatements_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTest_MacroStatements_Test_vtable {
        destroy: WasmMacroGenTest_MacroStatements_Test::dtor,
        delete: |p0| unsafe {
            WasmMacroGenTest_MacroStatements_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmMacroGenTest_MacroStatements_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmMacroGenTest_MacroStatements_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let code: [u8; 11] = [
                kExprLoop as u8,
                kVoidCode,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprIf as u8,
                kVoidCode,
                kExprNop as u8,
                kExprBr as u8,
                1,
                kExprEnd as u8,
                kExprEnd as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(11)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &11,
                    &size_of::<[u8; 11]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            89,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(7)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &7,
                &size_of::<[u8; 7]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(7)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &7,
                &size_of::<[u8; 7]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_MacroStatements_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_MacroStatements_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_MacroStatements_Test_test_info_() {
    *WasmMacroGenTest_MacroStatements_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_488a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MacroStatements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                88,
            ),
            unique_ptr_488a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_MacroStatements_Test>>(
                    TestFactoryImpl::<WasmMacroGenTest_MacroStatements_Test>::internal_new_9dfd2c5190092b4c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_MacroStatements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_BrTable_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_BrTable_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_BrTable_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_BrTable_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_BrTable_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_BrTable_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_BrTable_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_BrTable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_BrTable_Test_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTest_BrTable_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTest_BrTable_Test_vtable {
            destroy: WasmMacroGenTest_BrTable_Test::dtor,
            delete: |p0| unsafe {
                WasmMacroGenTest_BrTable_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmMacroGenTest_BrTable_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmMacroGenTest_BrTable_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprBrTable as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                0 & (1u8 << 7).wrapping_sub(1),
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        let code: [u8; 6] = [
            kExprI32Const as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            kExprBrTable as u8,
            2 & (1u8 << 7).wrapping_sub(1),
            0 & (1u8 << 7).wrapping_sub(1),
            0 & (1u8 << 7).wrapping_sub(1),
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(6)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &6,
                &size_of::<[u8; 6]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_BrTable_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_BrTable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_BrTable_Test_test_info_() {
    *WasmMacroGenTest_BrTable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e6b3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BrTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                96,
            ),
            unique_ptr_e6b3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_BrTable_Test>>(TestFactoryImpl::<
                    WasmMacroGenTest_BrTable_Test,
                >::internal_new_82400(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_BrTable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Expressions_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Expressions_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_Expressions_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_Expressions_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_Expressions_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_Expressions_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_Expressions_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_Expressions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_Expressions_Test_VTABLE: rt::Const<
    (rt::VTable<WasmMacroGenTest_Expressions_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTest_Expressions_Test_vtable {
        destroy: WasmMacroGenTest_Expressions_Test::dtor,
        delete: |p0| unsafe {
            WasmMacroGenTest_Expressions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmMacroGenTest_Expressions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmMacroGenTest_Expressions_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                0,
                0,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            108,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                LoadStoreOpcodeOf(MachineType::Float64(), false) as u8,
                0,
                0,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            109,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                LoadStoreOpcodeOf(MachineType::Float32(), false) as u8,
                0,
                0,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            110,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI32Eqz as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            112,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
        }
        {
            let code: [u8; 4] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprBr as u8, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            114,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
        }
        {
            let code: [u8; 6] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprBrIf as u8,
                1,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(6)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &6,
                    &size_of::<[u8; 6]>(),
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            115,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
        }
        {
            let code: [u8; 5] =
                [kExprBlock as u8, kVoidCode, kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprEnd as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            117,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
        }
        {
            let code: [u8; 6] = [
                kExprBlock as u8,
                kVoidCode,
                kExprNop as u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprEnd as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(6)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &6,
                    &size_of::<[u8; 6]>(),
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor(
                            t_42.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            118,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                }
            }
        }
        {
            let code: [u8; 7] = [
                kExprBlock as u8,
                kVoidCode,
                kExprNop as u8,
                kExprNop as u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprEnd as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(7)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &7,
                    &size_of::<[u8; 7]>(),
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            119,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
        }
        {
            let code: [u8; 5] =
                [kExprLoop as u8, kVoidCode, kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprEnd as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_46, Message);
                        rt::temp!(t_48, AssertHelper);
                        Message::ctor(t_46.p());
                        let a_47 = t_46.live() as *const Message;
                        AssertHelper::ctor(
                            t_48.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            121,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_48.live(), a_47);
                    }
                }
            }
        }
        {
            let code: [u8; 6] = [
                kExprLoop as u8,
                kVoidCode,
                kExprNop as u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprEnd as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(6)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &6,
                    &size_of::<[u8; 6]>(),
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_49, Message);
                        rt::temp!(t_51, AssertHelper);
                        Message::ctor(t_49.p());
                        let a_50 = t_49.live() as *const Message;
                        AssertHelper::ctor(
                            t_51.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            122,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_51.live(), a_50);
                    }
                }
            }
        }
        let code: [u8; 7] = [
            kExprLoop as u8,
            kVoidCode,
            kExprNop as u8,
            kExprNop as u8,
            kExprI32Const as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            kExprEnd as u8,
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(7)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &7,
                &size_of::<[u8; 7]>(),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_Expressions_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_Expressions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_Expressions_Test_test_info_() {
    *WasmMacroGenTest_Expressions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_74e1_774e1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Expressions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                101,
            ),
            __Cr_unique_ptr_74e1_774e1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_Expressions_Test>>(TestFactoryImpl::<
                    WasmMacroGenTest_Expressions_Test,
                >::internal_new_924de(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_Expressions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_CallFunction_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_CallFunction_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_CallFunction_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_CallFunction_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_CallFunction_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_CallFunction_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_CallFunction_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_CallFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_CallFunction_Test_VTABLE: rt::Const<(
    rt::VTable<WasmMacroGenTest_CallFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTest_CallFunction_Test_vtable {
        destroy: WasmMacroGenTest_CallFunction_Test::dtor,
        delete: |p0| unsafe {
            WasmMacroGenTest_CallFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmMacroGenTest_CallFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmMacroGenTest_CallFunction_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(2)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &2,
                &size_of::<[u8; 2]>(),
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
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let code: [u8; 4] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprCallFunction as u8, 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(4)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &4,
                    &size_of::<[u8; 4]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            131,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        let code: [u8; 6] = [
            kExprI32Const as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            kExprI32Const as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            kExprCallFunction as u8,
            1,
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(6)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &6,
                &size_of::<[u8; 6]>(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_CallFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_CallFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_CallFunction_Test_test_info_() {
    *WasmMacroGenTest_CallFunction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_73a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CallFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                126,
            ),
            unique_ptr_73a2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_CallFunction_Test>>(TestFactoryImpl::<
                    WasmMacroGenTest_CallFunction_Test,
                >::internal_new_37cf8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_CallFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_CallIndirect_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_CallIndirect_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_CallIndirect_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_CallIndirect_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_CallIndirect_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_CallIndirect_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_CallIndirect_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_CallIndirect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_CallIndirect_Test_VTABLE: rt::Const<(
    rt::VTable<WasmMacroGenTest_CallIndirect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTest_CallIndirect_Test_vtable {
        destroy: WasmMacroGenTest_CallIndirect_Test::dtor,
        delete: |p0| unsafe {
            WasmMacroGenTest_CallIndirect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmMacroGenTest_CallIndirect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmMacroGenTest_CallIndirect_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let code: [u8; 5] =
                [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprCallIndirect as u8, ToByte(0), 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            136,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            let code: [u8; 5] =
                [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprCallIndirect as u8, ToByte(1), 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            137,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        {
            let code: [u8; 5] =
                [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprCallIndirect as u8, ToByte(11), 0];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            138,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        {
            let code: [u8; 7] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprCallIndirect as u8,
                ToByte(0),
                0,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(7)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &7,
                    &size_of::<[u8; 7]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            140,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        let code: [u8; 9] = [
            kExprI32Const as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            kExprI32Const as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            kExprI32Const as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            kExprCallIndirect as u8,
            ToByte(1),
            0,
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(9)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &9,
                &size_of::<[u8; 9]>(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_CallIndirect_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_CallIndirect_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_CallIndirect_Test_test_info_() {
    *WasmMacroGenTest_CallIndirect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1a01);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CallIndirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                135,
            ),
            unique_ptr_1a01::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_CallIndirect_Test>>(TestFactoryImpl::<
                    WasmMacroGenTest_CallIndirect_Test,
                >::internal_new_bfe0b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_CallIndirect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Int32Ops_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Int32Ops_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_Int32Ops_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_Int32Ops_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_Int32Ops_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_Int32Ops_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_Int32Ops_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_Int32Ops_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_Int32Ops_Test_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTest_Int32Ops_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTest_Int32Ops_Test_vtable {
            destroy: WasmMacroGenTest_Int32Ops_Test::dtor,
            delete: |p0| unsafe {
                WasmMacroGenTest_Int32Ops_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmMacroGenTest_Int32Ops_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmMacroGenTest_Int32Ops_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Add as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            145,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Sub as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            146,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Mul as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            147,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32DivS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            148,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32DivU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            149,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32RemS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            150,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32RemU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            151,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32And as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            152,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Ior as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            153,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Xor as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            154,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Shl as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            155,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32ShrU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            156,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32ShrS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            157,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Ror as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor(
                            t_42.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            158,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Rol as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            159,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Eq as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_46, Message);
                        rt::temp!(t_48, AssertHelper);
                        Message::ctor(t_46.p());
                        let a_47 = t_46.live() as *const Message;
                        AssertHelper::ctor(
                            t_48.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            160,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_48.live(), a_47);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32LtS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_49, Message);
                        rt::temp!(t_51, AssertHelper);
                        Message::ctor(t_49.p());
                        let a_50 = t_49.live() as *const Message;
                        AssertHelper::ctor(
                            t_51.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            162,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_51.live(), a_50);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32LeS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_52, Message);
                        rt::temp!(t_54, AssertHelper);
                        Message::ctor(t_52.p());
                        let a_53 = t_52.live() as *const Message;
                        AssertHelper::ctor(
                            t_54.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            163,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_54.live(), a_53);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32LtU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_55, Message);
                        rt::temp!(t_57, AssertHelper);
                        Message::ctor(t_55.p());
                        let a_56 = t_55.live() as *const Message;
                        AssertHelper::ctor(
                            t_57.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            164,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_57.live(), a_56);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32LeU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_58, Message);
                        rt::temp!(t_60, AssertHelper);
                        Message::ctor(t_58.p());
                        let a_59 = t_58.live() as *const Message;
                        AssertHelper::ctor(
                            t_60.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            165,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_60.live(), a_59);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32GtS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_61, Message);
                        rt::temp!(t_63, AssertHelper);
                        Message::ctor(t_61.p());
                        let a_62 = t_61.live() as *const Message;
                        AssertHelper::ctor(
                            t_63.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            167,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_63.live(), a_62);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32GeS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_64, Message);
                        rt::temp!(t_66, AssertHelper);
                        Message::ctor(t_64.p());
                        let a_65 = t_64.live() as *const Message;
                        AssertHelper::ctor(
                            t_66.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            168,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_66.live(), a_65);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32GtU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_67, Message);
                        rt::temp!(t_69, AssertHelper);
                        Message::ctor(t_67.p());
                        let a_68 = t_67.live() as *const Message;
                        AssertHelper::ctor(
                            t_69.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            169,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_69.live(), a_68);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32GeU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_70, Message);
                        rt::temp!(t_72, AssertHelper);
                        Message::ctor(t_70.p());
                        let a_71 = t_70.live() as *const Message;
                        AssertHelper::ctor(
                            t_72.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            170,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_72.live(), a_71);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI32Clz as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_73, Message);
                        rt::temp!(t_75, AssertHelper);
                        Message::ctor(t_73.p());
                        let a_74 = t_73.live() as *const Message;
                        AssertHelper::ctor(
                            t_75.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            172,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_75.live(), a_74);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI32Ctz as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_76, Message);
                        rt::temp!(t_78, AssertHelper);
                        Message::ctor(t_76.p());
                        let a_77 = t_76.live() as *const Message;
                        AssertHelper::ctor(
                            t_78.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            173,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_78.live(), a_77);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI32Popcnt as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_79, Message);
                        rt::temp!(t_81, AssertHelper);
                        Message::ctor(t_79.p());
                        let a_80 = t_79.live() as *const Message;
                        AssertHelper::ctor(
                            t_81.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            174,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_81.live(), a_80);
                    }
                }
            }
        }
        let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI32Eqz as u8];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(3)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &3,
                &size_of::<[u8; 3]>(),
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_Int32Ops_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_Int32Ops_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_Int32Ops_Test_test_info_() {
    *WasmMacroGenTest_Int32Ops_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2861);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32Ops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                144,
            ),
            unique_ptr_2861::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_Int32Ops_Test>>(TestFactoryImpl::<
                    WasmMacroGenTest_Int32Ops_Test,
                >::internal_new_1ed03(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_Int32Ops_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Int64Ops_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Int64Ops_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_Int64Ops_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_Int64Ops_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_Int64Ops_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_Int64Ops_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_Int64Ops_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_Int64Ops_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_Int64Ops_Test_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTest_Int64Ops_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTest_Int64Ops_Test_vtable {
            destroy: WasmMacroGenTest_Int64Ops_Test::dtor,
            delete: |p0| unsafe {
                WasmMacroGenTest_Int64Ops_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmMacroGenTest_Int64Ops_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmMacroGenTest_Int64Ops_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Add as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            180,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Sub as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            181,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Mul as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            182,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64DivS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            183,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64DivU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            184,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64RemS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            185,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64RemU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            186,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64And as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            187,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Ior as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            188,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Xor as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            189,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Shl as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            190,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64ShrU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            191,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64ShrS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            192,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Ror as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor(
                            t_42.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            193,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Rol as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            194,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64Eq as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_46, Message);
                        rt::temp!(t_48, AssertHelper);
                        Message::ctor(t_46.p());
                        let a_47 = t_46.live() as *const Message;
                        AssertHelper::ctor(
                            t_48.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            195,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_48.live(), a_47);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64LtS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_49, Message);
                        rt::temp!(t_51, AssertHelper);
                        Message::ctor(t_49.p());
                        let a_50 = t_49.live() as *const Message;
                        AssertHelper::ctor(
                            t_51.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            197,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_51.live(), a_50);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64LeS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_52, Message);
                        rt::temp!(t_54, AssertHelper);
                        Message::ctor(t_52.p());
                        let a_53 = t_52.live() as *const Message;
                        AssertHelper::ctor(
                            t_54.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            198,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_54.live(), a_53);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64LtU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_55, Message);
                        rt::temp!(t_57, AssertHelper);
                        Message::ctor(t_55.p());
                        let a_56 = t_55.live() as *const Message;
                        AssertHelper::ctor(
                            t_57.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            199,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_57.live(), a_56);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64LeU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_58, Message);
                        rt::temp!(t_60, AssertHelper);
                        Message::ctor(t_58.p());
                        let a_59 = t_58.live() as *const Message;
                        AssertHelper::ctor(
                            t_60.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            200,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_60.live(), a_59);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64GtS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_61, Message);
                        rt::temp!(t_63, AssertHelper);
                        Message::ctor(t_61.p());
                        let a_62 = t_61.live() as *const Message;
                        AssertHelper::ctor(
                            t_63.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            202,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_63.live(), a_62);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64GeS as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_64, Message);
                        rt::temp!(t_66, AssertHelper);
                        Message::ctor(t_64.p());
                        let a_65 = t_64.live() as *const Message;
                        AssertHelper::ctor(
                            t_66.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            203,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_66.live(), a_65);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64GtU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_67, Message);
                        rt::temp!(t_69, AssertHelper);
                        Message::ctor(t_67.p());
                        let a_68 = t_67.live() as *const Message;
                        AssertHelper::ctor(
                            t_69.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            204,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_69.live(), a_68);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI64GeU as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_70, Message);
                        rt::temp!(t_72, AssertHelper);
                        Message::ctor(t_70.p());
                        let a_71 = t_70.live() as *const Message;
                        AssertHelper::ctor(
                            t_72.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            205,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_72.live(), a_71);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI64Clz as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_73, Message);
                        rt::temp!(t_75, AssertHelper);
                        Message::ctor(t_73.p());
                        let a_74 = t_73.live() as *const Message;
                        AssertHelper::ctor(
                            t_75.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            207,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_75.live(), a_74);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI64Ctz as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_76, Message);
                        rt::temp!(t_78, AssertHelper);
                        Message::ctor(t_76.p());
                        let a_77 = t_76.live() as *const Message;
                        AssertHelper::ctor(
                            t_78.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            208,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_78.live(), a_77);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI64Popcnt as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_79, Message);
                        rt::temp!(t_81, AssertHelper);
                        Message::ctor(t_79.p());
                        let a_80 = t_79.live() as *const Message;
                        AssertHelper::ctor(
                            t_81.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            209,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_81.live(), a_80);
                    }
                }
            }
        }
        let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI64Eqz as u8];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(3)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &3,
                &size_of::<[u8; 3]>(),
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_Int64Ops_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_Int64Ops_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_Int64Ops_Test_test_info_() {
    *WasmMacroGenTest_Int64Ops_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5c63_55c63);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int64Ops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                179,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                179,
            ),
            __Cr_unique_ptr_5c63_55c63::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_Int64Ops_Test>>(TestFactoryImpl::<
                    WasmMacroGenTest_Int64Ops_Test,
                >::internal_new_d1a25(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_Int64Ops_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Float32Ops_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Float32Ops_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_Float32Ops_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_Float32Ops_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_Float32Ops_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_Float32Ops_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_Float32Ops_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_Float32Ops_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_Float32Ops_Test_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTest_Float32Ops_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTest_Float32Ops_Test_vtable {
            destroy: WasmMacroGenTest_Float32Ops_Test::dtor,
            delete: |p0| unsafe {
                WasmMacroGenTest_Float32Ops_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmMacroGenTest_Float32Ops_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmMacroGenTest_Float32Ops_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF32Add as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            215,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF32Sub as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            216,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF32Mul as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            217,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF32Div as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            218,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF32Min as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            219,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF32Max as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            220,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF32CopySign as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            221,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32Abs as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            223,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32Neg as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            224,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32Ceil as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            225,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32Floor as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            226,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32Trunc as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            227,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32NearestInt as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            228,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32Sqrt as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor(
                            t_42.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            229,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF32Eq as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            231,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF32Lt as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_46, Message);
                        rt::temp!(t_48, AssertHelper);
                        Message::ctor(t_46.p());
                        let a_47 = t_46.live() as *const Message;
                        AssertHelper::ctor(
                            t_48.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            232,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_48.live(), a_47);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF32Le as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_49, Message);
                        rt::temp!(t_51, AssertHelper);
                        Message::ctor(t_49.p());
                        let a_50 = t_49.live() as *const Message;
                        AssertHelper::ctor(
                            t_51.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            233,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_51.live(), a_50);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF32Gt as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_52, Message);
                        rt::temp!(t_54, AssertHelper);
                        Message::ctor(t_52.p());
                        let a_53 = t_52.live() as *const Message;
                        AssertHelper::ctor(
                            t_54.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            234,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_54.live(), a_53);
                    }
                }
            }
        }
        let code: [u8; 5] = [
            kExprI32Const as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            kExprI32Const as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            kExprF32Ge as u8,
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(5)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &5,
                &size_of::<[u8; 5]>(),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_Float32Ops_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_Float32Ops_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_Float32Ops_Test_test_info_() {
    *WasmMacroGenTest_Float32Ops_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_737d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float32Ops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                214,
            ),
            unique_ptr_737d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_Float32Ops_Test>>(TestFactoryImpl::<
                    WasmMacroGenTest_Float32Ops_Test,
                >::internal_new_2da9a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_Float32Ops_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Float64Ops_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Float64Ops_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_Float64Ops_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_Float64Ops_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_Float64Ops_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_Float64Ops_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_Float64Ops_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_Float64Ops_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_Float64Ops_Test_VTABLE: rt::Const<(rt::VTable<WasmMacroGenTest_Float64Ops_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmMacroGenTest_Float64Ops_Test_vtable {
            destroy: WasmMacroGenTest_Float64Ops_Test::dtor,
            delete: |p0| unsafe {
                WasmMacroGenTest_Float64Ops_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmMacroGenTest_Float64Ops_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmMacroGenTest_Float64Ops_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF64Add as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            239,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF64Sub as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            240,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF64Mul as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            241,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF64Div as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            242,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF64Min as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            243,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF64Max as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            244,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF64CopySign as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            245,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64Abs as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            247,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64Neg as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            248,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64Ceil as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            249,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64Floor as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            250,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64Trunc as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            251,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64NearestInt as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            252,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64Sqrt as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor(
                            t_42.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            253,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF64Eq as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            255,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF64Lt as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_46, Message);
                        rt::temp!(t_48, AssertHelper);
                        Message::ctor(t_46.p());
                        let a_47 = t_46.live() as *const Message;
                        AssertHelper::ctor(
                            t_48.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            256,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_48.live(), a_47);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF64Le as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_49, Message);
                        rt::temp!(t_51, AssertHelper);
                        Message::ctor(t_49.p());
                        let a_50 = t_49.live() as *const Message;
                        AssertHelper::ctor(
                            t_51.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            257,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_51.live(), a_50);
                    }
                }
            }
        }
        {
            let code: [u8; 5] = [
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprF64Gt as u8,
            ];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(5)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &5,
                    &size_of::<[u8; 5]>(),
                );
                let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_52, Message);
                        rt::temp!(t_54, AssertHelper);
                        Message::ctor(t_52.p());
                        let a_53 = t_52.live() as *const Message;
                        AssertHelper::ctor(
                            t_54.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            258,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_54.live(), a_53);
                    }
                }
            }
        }
        let code: [u8; 5] = [
            kExprI32Const as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            kExprI32Const as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            kExprF64Ge as u8,
        ];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(5)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &5,
                &size_of::<[u8; 5]>(),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_Float64Ops_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_Float64Ops_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_Float64Ops_Test_test_info_() {
    *WasmMacroGenTest_Float64Ops_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bacf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float64Ops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                238,
            ),
            unique_ptr_bacf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_Float64Ops_Test>>(TestFactoryImpl::<
                    WasmMacroGenTest_Float64Ops_Test,
                >::internal_new_4dc9b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_Float64Ops_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Conversions_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_Conversions_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_Conversions_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_Conversions_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_Conversions_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_Conversions_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_Conversions_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_Conversions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_Conversions_Test_VTABLE: rt::Const<
    (rt::VTable<WasmMacroGenTest_Conversions_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTest_Conversions_Test_vtable {
        destroy: WasmMacroGenTest_Conversions_Test::dtor,
        delete: |p0| unsafe {
            WasmMacroGenTest_Conversions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmMacroGenTest_Conversions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmMacroGenTest_Conversions_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI32SConvertF32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            263,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI32SConvertF64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            264,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI32UConvertF32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            265,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI32UConvertF64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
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
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            266,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI32ConvertI64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            267,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI64SConvertF32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            268,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI64SConvertF64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            269,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI64UConvertF32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            270,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI64UConvertF64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            271,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI64SConvertI32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            272,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprI64UConvertI32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            273,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32SConvertI32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            274,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32UConvertI32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            275,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32SConvertI64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor(
                            t_42.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            276,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32UConvertI64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            277,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32ConvertF64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_46, Message);
                        rt::temp!(t_48, AssertHelper);
                        Message::ctor(t_46.p());
                        let a_47 = t_46.live() as *const Message;
                        AssertHelper::ctor(
                            t_48.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            278,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_48.live(), a_47);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF32ReinterpretI32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_49, Message);
                        rt::temp!(t_51, AssertHelper);
                        Message::ctor(t_49.p());
                        let a_50 = t_49.live() as *const Message;
                        AssertHelper::ctor(
                            t_51.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            279,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_51.live(), a_50);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64SConvertI32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_52, Message);
                        rt::temp!(t_54, AssertHelper);
                        Message::ctor(t_52.p());
                        let a_53 = t_52.live() as *const Message;
                        AssertHelper::ctor(
                            t_54.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            280,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_54.live(), a_53);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64UConvertI32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_55, Message);
                        rt::temp!(t_57, AssertHelper);
                        Message::ctor(t_55.p());
                        let a_56 = t_55.live() as *const Message;
                        AssertHelper::ctor(
                            t_57.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            281,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_57.live(), a_56);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64SConvertI64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_58, Message);
                        rt::temp!(t_60, AssertHelper);
                        Message::ctor(t_58.p());
                        let a_59 = t_58.live() as *const Message;
                        AssertHelper::ctor(
                            t_60.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            282,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_60.live(), a_59);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64UConvertI64 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_61, Message);
                        rt::temp!(t_63, AssertHelper);
                        Message::ctor(t_61.p());
                        let a_62 = t_61.live() as *const Message;
                        AssertHelper::ctor(
                            t_63.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            283,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_63.live(), a_62);
                    }
                }
            }
        }
        {
            let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64ConvertF32 as u8];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(3)".as_ptr(),
                    c"sizeof(code)".as_ptr(),
                    &3,
                    &size_of::<[u8; 3]>(),
                );
                let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_64, Message);
                        rt::temp!(t_66, AssertHelper);
                        Message::ctor(t_64.p());
                        let a_65 = t_64.live() as *const Message;
                        AssertHelper::ctor(
                            t_66.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                            284,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_66.live(), a_65);
                    }
                }
            }
        }
        let code: [u8; 3] = [kExprI32Const as u8, 0 & (1u8 << 7).wrapping_sub(1), kExprF64ReinterpretI64 as u8];
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"static_cast<size_t>(3)".as_ptr(),
                c"sizeof(code)".as_ptr(),
                &3,
                &size_of::<[u8; 3]>(),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_Conversions_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_Conversions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_Conversions_Test_test_info_() {
    *WasmMacroGenTest_Conversions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7de6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Conversions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                262,
            ),
            unique_ptr_7de6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_Conversions_Test>>(TestFactoryImpl::<
                    WasmMacroGenTest_Conversions_Test,
                >::internal_new_72da5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_Conversions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

pub static kMemTypes: rt::Const<[MachineType; 10]> = rt::Const::new([
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kUint64 },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_LoadsAndStores_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_LoadsAndStores_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_LoadsAndStores_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_LoadsAndStores_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_LoadsAndStores_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_LoadsAndStores_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_LoadsAndStores_Test),
    pub Setup: unsafe fn(*mut WasmMacroGenTest_LoadsAndStores_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_LoadsAndStores_Test_VTABLE: rt::Const<(
    rt::VTable<WasmMacroGenTest_LoadsAndStores_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTest_LoadsAndStores_Test_vtable {
        destroy: WasmMacroGenTest_LoadsAndStores_Test::dtor,
        delete: |p0| unsafe {
            WasmMacroGenTest_LoadsAndStores_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmMacroGenTest_LoadsAndStores_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmMacroGenTest_LoadsAndStores_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(kMemTypes.p()) {
            {
                let code: [u8; 5] = [
                    kExprI32Const as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    LoadStoreOpcodeOf(*(kMemTypes.p() as *const MachineType).add(i), false) as u8,
                    0,
                    0,
                ];
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"static_cast<size_t>(5)".as_ptr(),
                        c"sizeof(code)".as_ptr(),
                        &5,
                        &size_of::<[u8; 5]>(),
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
                                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                                296,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
            i += 1;
        }
        let mut i: usize = 0;
        while i < rt::len(kMemTypes.p()) {
            {
                let code: [u8; 7] = [
                    kExprI32Const as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    kExprLocalGet as u8,
                    0,
                    LoadStoreOpcodeOf(*(kMemTypes.p() as *const MachineType).add(i), true) as u8,
                    0,
                    0,
                ];
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"static_cast<size_t>(7)".as_ptr(),
                        c"sizeof(code)".as_ptr(),
                        &7,
                        &size_of::<[u8; 7]>(),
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
                                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                                299,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_LoadsAndStores_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_LoadsAndStores_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_LoadsAndStores_Test_test_info_() {
    *WasmMacroGenTest_LoadsAndStores_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3dc2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoadsAndStores".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                294,
            ),
            unique_ptr_3dc2::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_LoadsAndStores_Test>>(TestFactoryImpl::<
                        WasmMacroGenTest_LoadsAndStores_Test,
                    >::internal_new_994c8(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_LoadsAndStores_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_LoadsAndStoresWithOffset_Test {
    pub base: WasmMacroGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMacroGenTest_LoadsAndStoresWithOffset_Test_vtable {
    pub destroy: unsafe fn(*mut WasmMacroGenTest_LoadsAndStoresWithOffset_Test),
    pub delete: unsafe fn(*mut WasmMacroGenTest_LoadsAndStoresWithOffset_Test),
    pub SetUp: unsafe fn(*mut WasmMacroGenTest_LoadsAndStoresWithOffset_Test),
    pub TearDown: unsafe fn(*mut WasmMacroGenTest_LoadsAndStoresWithOffset_Test),
    pub TestBody: unsafe fn(*mut WasmMacroGenTest_LoadsAndStoresWithOffset_Test),
    pub Setup:
        unsafe fn(*mut WasmMacroGenTest_LoadsAndStoresWithOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmMacroGenTest_LoadsAndStoresWithOffset_Test_VTABLE: rt::Const<(
    rt::VTable<WasmMacroGenTest_LoadsAndStoresWithOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmMacroGenTest_LoadsAndStoresWithOffset_Test_vtable {
        destroy: WasmMacroGenTest_LoadsAndStoresWithOffset_Test::dtor,
        delete: |p0| unsafe {
            WasmMacroGenTest_LoadsAndStoresWithOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmMacroGenTest_LoadsAndStoresWithOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmMacroGenTest_LoadsAndStoresWithOffset_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(kMemTypes.p()) {
            {
                let code: [u8; 5] = [
                    kExprI32Const as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    LoadStoreOpcodeOf(*(kMemTypes.p() as *const MachineType).add(i), false) as u8,
                    0,
                    11,
                ];
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"static_cast<size_t>(5)".as_ptr(),
                        c"sizeof(code)".as_ptr(),
                        &5,
                        &size_of::<[u8; 5]>(),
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
                                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                                305,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
            i += 1;
        }
        let mut i: usize = 0;
        while i < rt::len(kMemTypes.p()) {
            {
                let code: [u8; 7] = [
                    kExprI32Const as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    kExprLocalGet as u8,
                    0,
                    LoadStoreOpcodeOf(*(kMemTypes.p() as *const MachineType).add(i), true) as u8,
                    0,
                    13,
                ];
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"static_cast<size_t>(7)".as_ptr(),
                        c"sizeof(code)".as_ptr(),
                        &7,
                        &size_of::<[u8; 7]>(),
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
                                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                                309,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmMacroGenTest::ctor(this as *mut WasmMacroGenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmMacroGenTest_LoadsAndStoresWithOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmMacroGenTest_LoadsAndStoresWithOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmMacroGenTest_LoadsAndStoresWithOffset_Test_test_info_() {
    *WasmMacroGenTest_LoadsAndStoresWithOffset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a24d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmMacroGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoadsAndStoresWithOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmMacroGenTest(),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<WasmMacroGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-macro-gen-unittest.cc".as_ptr(),
                303,
            ),
            unique_ptr_a24d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmMacroGenTest_LoadsAndStoresWithOffset_Test>>(
                    TestFactoryImpl::<WasmMacroGenTest_LoadsAndStoresWithOffset_Test>::internal_new_4985f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmMacroGenTest_LoadsAndStoresWithOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmMacroGenTest::dtor(this as *mut WasmMacroGenTest); }
}
