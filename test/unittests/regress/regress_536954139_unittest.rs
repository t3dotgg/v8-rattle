// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-536954139-unittest.cc

use std::ptr;
use crate::lib::array::array;
use crate::lib::memory::{UniquePtrDisasmX64RegressTestRegress536954139Test, allocator, make_unique};
use crate::lib::string::{string, strstr};
use crate::src::base::vector::Vector;
use crate::src::diagnostics::disasm::{Disassembler, NameConverter, UnimplementedOpcodeAction};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_i8_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::TestWithContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct DisasmX64RegressTestRegress536954139Test {
    pub base: TestWithContext,
}

rt::derives!(DisasmX64RegressTestRegress536954139Test, base: TestWithContext);

impl DisasmX64RegressTestRegress536954139Test {
    pub unsafe fn test_body(&self) {
        // `62 F2 75 08 39 C2` should disassemble as `vpminsd`, not `vpminsq`.
        let mut code: [u8; 6] = [0x62, 0xF2, 0x75, 8, 0x39, 0xC2];
        rt::local!(converter = NameConverter::construct());
        let disassembler = Disassembler::new(converter, UnimplementedOpcodeAction::AbortOnUnimplementedOpcode);
        rt::local!(buffer, array<i8, 128>);
        *buffer.index_mut(0).m() = 0;
        disassembler.instruction_decode(Vector::from_array(buffer), code.p().cast());
        // The disassembled string should contain "vpminsd".
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i8_ptr(c"nullptr".p(), c"strstr(buffer.data(), \"vpminsd\")".p(), Ptr::to(&mut Ptr::null()), Ptr::to(&mut strstr(buffer.data_mut(), c"vpminsd".p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            let a = t.shl_4(buffer.data_mut());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/regress/regress-536954139-unittest.cc".p(),
                    29,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(a);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64RegressTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regress536954139".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regress/regress-536954139-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 17)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regress/regress-536954139-unittest.cc".p(), 17), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regress/regress-536954139-unittest.cc".p(), 17), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisasmX64RegressTestRegress536954139Test>(TestFactoryImpl::<DisasmX64RegressTestRegress536954139Test>::new_disasm_x64_regress_test_regress536954139_test())).0).release().cast())
    };
}

impl DisasmX64RegressTestRegress536954139Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DISASM_X64_REGRESS_TEST_REGRESS536954139_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: DisasmX64RegressTestRegress536954139TestVtable {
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
