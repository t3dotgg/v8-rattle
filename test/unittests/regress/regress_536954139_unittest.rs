// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-536954139-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_9f0b};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::{string, strstr_i8_ptr_i8_ptr_f5909};
use crate::src::base::vector::base_Vector_02473;
use crate::src::diagnostics::disasm::{Disassembler, NameConverter};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_mutrtcvoid_i8_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64RegressTest_Regress536954139_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64RegressTest_Regress536954139_Test_vtable {
    pub destroy: unsafe fn(*mut DisasmX64RegressTest_Regress536954139_Test),
    pub delete: unsafe fn(*mut DisasmX64RegressTest_Regress536954139_Test),
    pub SetUp: unsafe fn(*mut DisasmX64RegressTest_Regress536954139_Test),
    pub TearDown: unsafe fn(*mut DisasmX64RegressTest_Regress536954139_Test),
    pub TestBody: unsafe fn(*mut DisasmX64RegressTest_Regress536954139_Test),
    pub Setup: unsafe fn(*mut DisasmX64RegressTest_Regress536954139_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DisasmX64RegressTest_Regress536954139_Test_VTABLE: rt::Const<(
    rt::VTable<DisasmX64RegressTest_Regress536954139_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisasmX64RegressTest_Regress536954139_Test_vtable {
        destroy: DisasmX64RegressTest_Regress536954139_Test::dtor,
        delete: |p0| unsafe {
            DisasmX64RegressTest_Regress536954139_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DisasmX64RegressTest_Regress536954139_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DisasmX64RegressTest_Regress536954139_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DisasmX64RegressTest_Regress536954139_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // `62 F2 75 08 39 C2` should disassemble as `vpminsd`, not `vpminsq`.
        let mut code: [u8; 6] = [0x62, 0xF2, 0x75, 8, 0x39, 0xC2];
        rt::local!(converter, NameConverter);
        NameConverter::ctor(converter);
        let mut disassembler = Disassembler::new(converter, Disassembler::kAbortOnUnimplementedOpcode);
        rt::local!(buffer, __Cr_array_b7f31<i8, 128>);
        *__Cr_array_b7f31::<i8, 128>::op_index(buffer, 0) = 0;
        Disassembler::InstructionDecode(
            &raw mut disassembler,
            base_Vector_02473::<i8>::new_T_64::<128>(buffer),
            &raw mut code as *mut u8,
        );
        // The disassembled string should contain "vpminsd".
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_i8_ptr(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"strstr(buffer.data(), \"vpminsd\")".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &strstr_i8_ptr_i8_ptr_f5909(__Cr_array_b7f31::<i8, 128>::data(buffer), c"vpminsd".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_3 = Message::op_shl_i8_i8_ptr_ref(t_1.live(), __Cr_array_b7f31::<i8, 128>::data(buffer))
                        as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/regress/regress-536954139-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static DisasmX64RegressTest_Regress536954139_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DisasmX64RegressTest_Regress536954139_Test_test_info_() {
    *DisasmX64RegressTest_Regress536954139_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f0b);
        string::ctor_0(t_1.p(), c"DisasmX64RegressTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress536954139".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regress/regress-536954139-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/regress/regress-536954139-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/regress/regress-536954139-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_9f0b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DisasmX64RegressTest_Regress536954139_Test>>(
                    TestFactoryImpl::<DisasmX64RegressTest_Regress536954139_Test>::internal_new_d1d82(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisasmX64RegressTest_Regress536954139_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
