// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-536954139-unittest.cc

use crate::lib::array::array;
use crate::lib::memory::{UniquePtrDisasmX64RegressTestRegress536954139Test, allocator, make_unique};
use crate::lib::string::{basic_string, strstr};
use crate::src::base::vector::Vector;
use crate::src::diagnostics::disasm::{Disassembler, NameConverter, UnimplementedOpcodeAction};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_i8_ptr_mutrtcvoid;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64RegressTestRegress536954139Test {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DisasmX64RegressTestRegress536954139Test {
    pub unsafe fn test_body(this: *mut Self) {
        // `62 F2 75 08 39 C2` should disassemble as `vpminsd`, not `vpminsq`.
        let mut code: [u8; 6] = [0x62, 0xF2, 0x75, 8, 0x39, 0xC2];
        rt::local!(converter = NameConverter::construct());
        let mut disassembler = Disassembler::new(converter, UnimplementedOpcodeAction::AbortOnUnimplementedOpcode);
        rt::local!(buffer, array<i8, 128>);
        *array::<i8, 128>::index(buffer, 0) = 0;
        Disassembler::instruction_decode(
            &raw mut disassembler,
            Vector::<i8>::from_array::<128>(buffer),
            &raw mut code as *mut u8,
        );
        // The disassembled string should contain "vpminsd".
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_i8_ptr_mutrtcvoid(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"strstr(buffer.data(), \"vpminsd\")".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &strstr(array::<i8, 128>::data(buffer), c"vpminsd".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_2(t.live(), array::<i8, 128>::data(buffer)) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/regress/regress-536954139-unittest.cc".as_ptr(),
                        29,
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
        rt::temp!(t_4, UniquePtrDisasmX64RegressTestRegress536954139Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"DisasmX64RegressTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress536954139".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regress/regress-536954139-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regress/regress-536954139-unittest.cc".as_ptr(),
                17,
            ),
            UniquePtrDisasmX64RegressTestRegress536954139Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DisasmX64RegressTestRegress536954139Test>>(TestFactoryImplVtable::<DisasmX64RegressTestRegress536954139Test>::new_disasm_x64_regress_test_regress536954139_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DisasmX64RegressTestRegress536954139Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DISASM_X64_REGRESS_TEST_REGRESS536954139_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64RegressTestRegress536954139TestVtable {
    pub destroy: unsafe fn(*mut DisasmX64RegressTestRegress536954139Test),
    pub delete: unsafe fn(*mut DisasmX64RegressTestRegress536954139Test),
    pub set_up: unsafe fn(*mut DisasmX64RegressTestRegress536954139Test),
    pub tear_down: unsafe fn(*mut DisasmX64RegressTestRegress536954139Test),
    pub test_body: unsafe fn(*mut DisasmX64RegressTestRegress536954139Test),
    pub setup: unsafe fn(*mut DisasmX64RegressTestRegress536954139Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_REGRESS_TEST_REGRESS536954139_TEST_VTABLE: rt::Const<(
    rt::VTable<DisasmX64RegressTestRegress536954139TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisasmX64RegressTestRegress536954139TestVtable {
        destroy: DisasmX64RegressTestRegress536954139Test::destroy,
        delete: |p0| unsafe {
            DisasmX64RegressTestRegress536954139Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DisasmX64RegressTestRegress536954139Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
