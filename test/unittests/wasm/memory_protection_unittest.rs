// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/memory-protection-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{pthread_kill, pthread_self, sigemptyset, stderr};
use crate::include::v8_metrics::RecorderContextId;
use crate::lib::memory::{
    UniquePtrMemoryProtectionTestCodeNotWritableAfterCompilationTest,
    UniquePtrMemoryProtectionTestCodeNotWritableAfterScopeTest,
    UniquePtrMemoryProtectionTestCodeWritableWithinScopeTest, allocator, default_delete, eq_value_ptrrtcvoid,
    make_unique, shared_ptr, unique_ptr,
};
use crate::lib::optional::OptionalCodeSpaceWriteScope;
use crate::lib::string::{add_string, string};
use crate::lib::tuple::{TupleParamGeneratorParamGenerator, TupleStringEndsWithMatcher, make_tuple_with_2_args_2};
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::logging::{check, check_eq, check_implies, check_not_null, check_null, cmp_ne_impl_i32, v8_fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_array};
use crate::src::base::vector::Vector;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::code_space_access::CodeSpaceWriteScope;
use crate::src::wasm::module_compiler::compile_to_native_module;
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::pgo::ProfileInformation;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeManager, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    CODE_SECTION_CODE, FUNCTION_SECTION_CODE, TYPE_SECTION_CODE, WASM_FUNCTION_TYPE_CODE, WASM_MAGIC, WASM_VERSION,
};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_opcodes::EXPR_END;
use crate::src::wasm::wasm_result::{ErrorThrower, Result};
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_i32, cmp_eq_impl_str};
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolBool, TupleBoolParamGenerator, get_copy_bool_0_bool, get_copy_bool_1_bool, get_mut_bool_0, get_mut_bool_1,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher, HasSubstrMatcher, any_of_ends_with_matcher,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_memory_protection_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    VariadicMatcher, ends_with, has_substr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface, WithParamInterfaceVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{MatcherString, PolymorphicMatcher};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{bool_, combine};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
    make_death_test_matcher_string_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolderBool, ParamGenerator, TestMetaFactory, TestParamInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, FLAGS_GTEST_DEATH_TEST_STYLE, ForkingDeathTest, exited_unsuccessfully,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// TODO(clemensb): Extend this to other OSes.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTest {
    pub base: TestWithNativeContext,
    pub native_module: shared_ptr<NativeModule>,
    pub code_refs: WasmCodeRefScope,
    pub code: Ptr<WasmCode>,
}

rt::derives!(MemoryProtectionTest, base: TestWithNativeContext);

impl MemoryProtectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMORY_PROTECTION_TEST_VTABLE));
        self.m().native_module = <shared_ptr<NativeModule>>::new();
        self.code_refs.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMORY_PROTECTION_TEST_VTABLE));
        self.code_refs.destroy();
        self.native_module.destroy();
        TestWithNativeContext::destroy(self);
    }

    #[inline]
    pub unsafe fn set_up(&self) {
        V8_FLAGS.wasm_lazy_compilation.set(false);
        // The key is initially write-protected.
        check_implies!(
            WasmCodeManager::has_memory_protection_key_support(),
            !WasmCodeManager::memory_protection_key_writable(),
            c"WasmCodeManager::HasMemoryProtectionKeySupport() implies !WasmCodeManager::MemoryProtectionKeyWritable()"
        );
    }

    #[inline]
    pub unsafe fn compile_module(&self) {
        rt::check!(eq_value_ptrrtcvoid(self.native_module, Ptr::null()), v8_fatal, c"(native_module_) == nullptr");
        self.native_module.assign_move(Ptr::to(&mut rt::scoped(self.compile_native_module()).0));
        self.m().code = self.native_module.get_code(0);
    }

    #[inline]
    pub unsafe fn code(&self) -> Ptr<WasmCode> { self.code }

    #[inline]
    pub unsafe fn code_is_protected(&self) -> bool { self.uses_pku() }

    #[inline]
    pub unsafe fn write_to_code(&self) { *self.code.instructions().index(0).m() = 0; }

    #[inline]
    pub unsafe fn assert_code_eventually_protected(&self) {
        let mut jump: i32 = 0;
        if !self.code_is_protected() {
            // Without protection, writing to code should always work.
            self.write_to_code();
            return;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(
                        c"{ WriteToCode(); base::OS::Sleep(base::TimeDelta::FromMilliseconds(10)); }".p(),
                        t,
                        c"../../test/unittests/wasm/memory-protection-unittest.cc".p(),
                        66,
                        gtest_dt.p(),
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                self.write_to_code();
                                OS::sleep(TimeDelta::from_milliseconds(10));
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/wasm/memory-protection-unittest.cc".p(),
                            66,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }

    #[inline]
    pub unsafe fn uses_pku(&self) -> bool {
        // M1 always uses MAP_JIT.
        WasmCodeManager::has_memory_protection_key_support()
    }

    #[inline]
    pub unsafe fn compile_native_module(&self) -> shared_ptr<NativeModule> {
        // Define the bytes for a module with a single empty function.
        rt::local!(bytes, UniqueArray<u8>);
        {
            rt::object!(UniqueArray<u8>, t = unique_copy_of_array::<u8, 24>(MODULE_BYTES.p()));
            bytes.construct_2(t);
        }
        let _bytes = rt::guard(bytes);
        let mut detected_features = WasmDetectedFeatures::new();
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module(
                WasmEnabledFeatures::all(),
                Vector::from_span(bytes.as_span()),
                false,
                detected_features.p()
            )
        );
        check!(result.ok(), c"result.ok()");
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(self.isolate(), Ptr::new(rt::EMPTY.as_ptr())));
        let no_compilation_id: i32 = 0;
        let no_profile_information: Ptr<ProfileInformation> = Ptr::null();
        let mut native_module: shared_ptr<NativeModule> = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            compile_to_native_module(
                self.isolate(),
                WasmEnabledFeatures::all(),
                detected_features,
                {
                    *t.p().m() = CompileTimeImports::new();
                    t.live()
                },
                thrower.p(),
                shared_ptr::from_shared_ptr_2(result.value_move()),
                {
                    t_2.p().construct(bytes);
                    t_2.live()
                },
                no_compilation_id,
                RecorderContextId::empty(),
                no_profile_information,
            )
        };
        let _native_module = rt::guard(native_module.p());
        check!(!thrower.error(), c"!thrower.error()");
        rt::check!(!eq_value_ptrrtcvoid(native_module, Ptr::null()), v8_fatal, c"(native_module) != nullptr");
        core::mem::forget(_native_module);
        native_module
    }
}

/// Define the bytes for a module with a single empty function.
pub static MODULE_BYTES: rt::Const<[u8; 24]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    4,
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    0,
    0,
    FUNCTION_SECTION_CODE as u8,
    2,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    CODE_SECTION_CODE as u8,
    4,
    1 & ((1 << 7) - 1),
    2,
    0,
    EXPR_END as u8,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTestVtable {
    pub destroy: unsafe fn(*mut MemoryProtectionTest),
    pub delete: unsafe fn(*mut MemoryProtectionTest),
    pub set_up: unsafe fn(*mut MemoryProtectionTest),
    pub tear_down: unsafe fn(*mut MemoryProtectionTest),
    pub test_body: unsafe fn(*mut MemoryProtectionTest),
    pub setup: unsafe fn(*mut MemoryProtectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_PROTECTION_TEST_VTABLE: rt::Const<(rt::VTable<MemoryProtectionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MemoryProtectionTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTestCodeNotWritableAfterCompilationTest {
    pub base: MemoryProtectionTest,
}

rt::derives!(MemoryProtectionTestCodeNotWritableAfterCompilationTest, base: MemoryProtectionTest);

impl MemoryProtectionTestCodeNotWritableAfterCompilationTest {
    pub unsafe fn test_body(&self) {
        self.compile_module();
        self.assert_code_eventually_protected();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryProtectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeNotWritableAfterCompilation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/memory-protection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_memory_protection_test(), SuiteApiResolver::<MemoryProtectionTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/memory-protection-unittest.cc".p(), 111), SuiteApiResolver::<MemoryProtectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/memory-protection-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryProtectionTestCodeNotWritableAfterCompilationTest>(TestFactoryImpl::<MemoryProtectionTestCodeNotWritableAfterCompilationTest>::new_memory_protection_test_code_not_writable_after_compilation_test())).0).release().cast())
    };
}

impl MemoryProtectionTestCodeNotWritableAfterCompilationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemoryProtectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_PROTECTION_TEST_CODE_NOT_WRITABLE_AFTER_COMPILATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemoryProtectionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTestCodeNotWritableAfterCompilationTestVtable {
    pub destroy: unsafe fn(*mut MemoryProtectionTestCodeNotWritableAfterCompilationTest),
    pub delete: unsafe fn(*mut MemoryProtectionTestCodeNotWritableAfterCompilationTest),
    pub set_up: unsafe fn(*mut MemoryProtectionTestCodeNotWritableAfterCompilationTest),
    pub tear_down: unsafe fn(*mut MemoryProtectionTestCodeNotWritableAfterCompilationTest),
    pub test_body: unsafe fn(*mut MemoryProtectionTestCodeNotWritableAfterCompilationTest),
    pub setup:
        unsafe fn(*mut MemoryProtectionTestCodeNotWritableAfterCompilationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_PROTECTION_TEST_CODE_NOT_WRITABLE_AFTER_COMPILATION_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryProtectionTestCodeNotWritableAfterCompilationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MemoryProtectionTestCodeNotWritableAfterCompilationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut MemoryProtectionTest).set_up() },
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
pub struct MemoryProtectionTestCodeWritableWithinScopeTest {
    pub base: MemoryProtectionTest,
}

rt::derives!(MemoryProtectionTestCodeWritableWithinScopeTest, base: MemoryProtectionTest);

impl MemoryProtectionTestCodeWritableWithinScopeTest {
    pub unsafe fn test_body(&self) {
        self.compile_module();
        rt::object!(write_scope = CodeSpaceWriteScope::construct());
        self.write_to_code();
    }
}

pub static MEMORY_PROTECTION_TEST_CODE_WRITABLE_WITHIN_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_memory_protection_test_code_writable_within_scope_test_test_info() {
    *MEMORY_PROTECTION_TEST_CODE_WRITABLE_WITHIN_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryProtectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeWritableWithinScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/memory-protection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 116)).0), get_type_id_memory_protection_test(), SuiteApiResolver::<MemoryProtectionTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/memory-protection-unittest.cc".p(), 116), SuiteApiResolver::<MemoryProtectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/memory-protection-unittest.cc".p(), 116), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryProtectionTestCodeWritableWithinScopeTest>(TestFactoryImpl::<MemoryProtectionTestCodeWritableWithinScopeTest>::new_memory_protection_test_code_writable_within_scope_test())).0).release().cast())
    };
}

impl MemoryProtectionTestCodeWritableWithinScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemoryProtectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_PROTECTION_TEST_CODE_WRITABLE_WITHIN_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemoryProtectionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTestCodeWritableWithinScopeTestVtable {
    pub destroy: unsafe fn(*mut MemoryProtectionTestCodeWritableWithinScopeTest),
    pub delete: unsafe fn(*mut MemoryProtectionTestCodeWritableWithinScopeTest),
    pub set_up: unsafe fn(*mut MemoryProtectionTestCodeWritableWithinScopeTest),
    pub tear_down: unsafe fn(*mut MemoryProtectionTestCodeWritableWithinScopeTest),
    pub test_body: unsafe fn(*mut MemoryProtectionTestCodeWritableWithinScopeTest),
    pub setup: unsafe fn(*mut MemoryProtectionTestCodeWritableWithinScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_PROTECTION_TEST_CODE_WRITABLE_WITHIN_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryProtectionTestCodeWritableWithinScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MemoryProtectionTestCodeWritableWithinScopeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut MemoryProtectionTest).set_up() },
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
pub struct MemoryProtectionTestCodeNotWritableAfterScopeTest {
    pub base: MemoryProtectionTest,
}

rt::derives!(MemoryProtectionTestCodeNotWritableAfterScopeTest, base: MemoryProtectionTest);

impl MemoryProtectionTestCodeNotWritableAfterScopeTest {
    pub unsafe fn test_body(&self) {
        self.compile_module();
        {
            rt::object!(write_scope = CodeSpaceWriteScope::construct());
            self.write_to_code();
        }
        self.assert_code_eventually_protected();
    }
}

pub static MEMORY_PROTECTION_TEST_CODE_NOT_WRITABLE_AFTER_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_memory_protection_test_code_not_writable_after_scope_test_test_info() {
    *MEMORY_PROTECTION_TEST_CODE_NOT_WRITABLE_AFTER_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryProtectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeNotWritableAfterScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/memory-protection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 122)).0), get_type_id_memory_protection_test(), SuiteApiResolver::<MemoryProtectionTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/memory-protection-unittest.cc".p(), 122), SuiteApiResolver::<MemoryProtectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/memory-protection-unittest.cc".p(), 122), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryProtectionTestCodeNotWritableAfterScopeTest>(TestFactoryImpl::<MemoryProtectionTestCodeNotWritableAfterScopeTest>::new_memory_protection_test_code_not_writable_after_scope_test())).0).release().cast())
    };
}

impl MemoryProtectionTestCodeNotWritableAfterScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemoryProtectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_PROTECTION_TEST_CODE_NOT_WRITABLE_AFTER_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemoryProtectionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTestCodeNotWritableAfterScopeTestVtable {
    pub destroy: unsafe fn(*mut MemoryProtectionTestCodeNotWritableAfterScopeTest),
    pub delete: unsafe fn(*mut MemoryProtectionTestCodeNotWritableAfterScopeTest),
    pub set_up: unsafe fn(*mut MemoryProtectionTestCodeNotWritableAfterScopeTest),
    pub tear_down: unsafe fn(*mut MemoryProtectionTestCodeNotWritableAfterScopeTest),
    pub test_body: unsafe fn(*mut MemoryProtectionTestCodeNotWritableAfterScopeTest),
    pub setup: unsafe fn(*mut MemoryProtectionTestCodeNotWritableAfterScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_PROTECTION_TEST_CODE_NOT_WRITABLE_AFTER_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryProtectionTestCodeNotWritableAfterScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MemoryProtectionTestCodeNotWritableAfterScopeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut MemoryProtectionTest).set_up() },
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
pub struct ParameterizedMemoryProtectionTestWithSignalHandling {
    pub base_memory_protection_test: MemoryProtectionTest,
    pub base_with_param_interface: WithParamInterface<TupleBoolBool>,
}

rt::derives!(ParameterizedMemoryProtectionTestWithSignalHandling, base_memory_protection_test: MemoryProtectionTest);

impl ParameterizedMemoryProtectionTestWithSignalHandling {
    #[inline]
    pub unsafe fn construct(&self) {
        MemoryProtectionTest::construct(self);
        *rt::base_after!(self.p(), MemoryProtectionTest, WithParamInterface<TupleBoolBool>).m() =
            WithParamInterface::<TupleBoolBool>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), MemoryProtectionTest, WithParamInterface<TupleBoolBool>).destroy();
        MemoryProtectionTest::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandlerScope {
    pub old_signal_handler: sigaction,
    pub handled_signals: i32,
    pub code_address: Ptr<u8>,
}

impl SignalHandlerScope {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().handled_signals = 0;
        self.m().code_address = Ptr::null();
        check_null!(*CURRENT_HANDLER_SCOPE.p(), c"(current_handler_scope_) == nullptr");
        *CURRENT_HANDLER_SCOPE.p().m() = self.p();
        rt::local!(sa, sigaction);
        *sa.__sigaction_handler.sa_sigaction().m() =
            rt::c_callback(Some(Self::handle_signal_plain as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(sa.sa_mask.p().raw());
        sa.m().sa_flags = 0x10000000 | 4 | 0x08000000;
        check_eq!(
            0,
            rt::sigaction(27i32, sa.raw() as *mut rt::c_void, self.old_signal_handler.p().raw() as *mut rt::c_void),
            c"0 == sigaction(27, &sa, &old_signal_handler_)"
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        check_eq!(*CURRENT_HANDLER_SCOPE.p(), self.p(), c"current_handler_scope_ == this");
        *CURRENT_HANDLER_SCOPE.p().m() = Ptr::null();
        rt::sigaction(27i32, self.old_signal_handler.p().raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn set_address_to_write_to_on_signal(&self, address: Ptr<u8>) {
        check_null!(self.code_address, c"(code_address_) == nullptr");
        check_not_null!(address, c"(address) != nullptr");
        self.m().code_address = address;
    }

    #[inline]
    pub unsafe fn num_handled_signals(&self) -> i32 { self.handled_signals }

    #[inline]
    pub unsafe fn handle_signal(signal: i32, p2: Ptr<siginfo_t>, p3: Ptr<rt::c_void>) {
        // We execute on POSIX only, so we just directly use {printf} and friends.
        if signal == 27 {
            rt::printf(c"Handled SIGPROF.\n".p(), rt::va!());
        } else {
            rt::printf(c"Handled unknown signal: %d.\n".p(), rt::va!(signal));
        }
        check_not_null!(*CURRENT_HANDLER_SCOPE.p(), c"(current_handler_scope_) != nullptr");
        let p = (*CURRENT_HANDLER_SCOPE.p()).handled_signals.p();
        *p.m() = (*p).wrapping_add(1);
        let write_address = (*CURRENT_HANDLER_SCOPE.p()).code_address;
        if !write_address.is_null() {
            // Print to the error output such that we can check against this message
            // in the ASSERT_DEATH_IF_SUPPORTED below.
            rt::fprintf(*stderr.p(), c"Writing to code.\n".p(), rt::va!());
            // This write will crash if code is protected.
            *write_address.m() = 0;
            rt::fprintf(*stderr.p(), c"Successfully wrote to code.\n".p(), rt::va!());
        }
    }

    pub unsafe fn handle_signal_plain(p0: i32, p1: *mut siginfo_t, p2: *mut rt::c_void) {
        Self::handle_signal(p0, Ptr::new(p1), Ptr::new(p2))
    }
}

impl rt::Destroy for SignalHandlerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SignalHandlerScope) { SignalHandlerScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedMemoryProtectionTestWithSignalHandlingVtable {
    pub destroy: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling),
    pub delete: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling),
    pub set_up: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling),
    pub tear_down: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling),
    pub test_body: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling),
    pub setup:
        unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_VTABLE: rt::Const<(
    rt::VTable<ParameterizedMemoryProtectionTestWithSignalHandlingVtable>,
    rt::VTable<WithParamInterfaceVtable<TupleBoolBool>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParameterizedMemoryProtectionTestWithSignalHandlingVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MemoryProtectionTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ParameterizedMemoryProtectionTestWithSignalHandling, base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleBoolBool> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ParameterizedMemoryProtectionTestWithSignalHandling, base_with_param_interface))
                    .cast::<ParameterizedMemoryProtectionTestWithSignalHandling>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ParameterizedMemoryProtectionTestWithSignalHandling, base_with_param_interface))
                    .cast::<ParameterizedMemoryProtectionTestWithSignalHandling>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ParameterizedMemoryProtectionTestWithSignalHandling, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static CURRENT_HANDLER_SCOPE: rt::Global<Ptr<SignalHandlerScope>> = rt::Global::new(Ptr::null());

pub unsafe fn print_memory_protection_and_signal_handling_test_param_plain(
    p0: *mut string,
    p1: TestParamInfo<TupleBoolBool>,
) {
    print_memory_protection_and_signal_handling_test_param(Ptr::new(p0), p1)
}

pub unsafe fn print_memory_protection_and_signal_handling_test_param(
    ret: Ptr<string>,
    mut info: TestParamInfo<TupleBoolBool>,
) {
    let write_in_signal_handler = *get_mut_bool_0(info.param.p());
    let open_write_scope = *get_mut_bool_1(info.param.p());
    rt::scoped!(
        string,
        t = string::with_value(
            if write_in_signal_handler { c"Write".p() } else { c"NoWrite".p() },
            rt::zeroed!(allocator<i8>)
        )
    );
    rt::object!(string, t_2 = add_string(t.p(), c"_".p()));
    add_string(ret, t_2, if open_write_scope { c"WithScope".p() } else { c"NoScope".p() });
}

pub unsafe fn gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<TupleBoolBool>,
) {
    gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_eval_generate_name_(
        Ptr::new(p0),
        Ptr::new(p1),
    )
}

pub unsafe fn gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<TupleBoolBool>>,
) {
    if always_false() {
        let mut t = rt::room!(TupleBoolParamGenerator);
        {
            rt::temp!(t_2, ParamGenerator<bool>);
            bool_(t_2.p());
            let a = t_2.live();
            rt::temp!(t_3, ParamGenerator<bool>);
            bool_(t_3.p());
            rt::temp!(t_4, CartesianProductHolderBool);
            combine::<
                ParamGenerator<bool>,
                TupleParamGeneratorParamGenerator<ParamGenerator<bool>, ParamGenerator<bool>>,
                _,
            >(t_4.p(), a, t_3.live());
            make_tuple_with_2_args_2::<
                CartesianProductHolderBool,
                Option<unsafe fn(*mut string, TestParamInfo<TupleBoolBool>)>,
                _,
                Ptr<CartesianProductHolderBool>,
                Option<unsafe fn(*mut string, TestParamInfo<TupleBoolBool>)>,
            >(t.p(), t_4.live(), Some(print_memory_protection_and_signal_handling_test_param_plain));
        }
        let _t = rt::guard(t.p());
    }
    print_memory_protection_and_signal_handling_test_param(ret, *info);
}

pub unsafe fn gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_eval_generator_plain(
    p0: *mut ParamGenerator<TupleBoolBool>,
) {
    gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_eval_generator_(
    ret: Ptr<ParamGenerator<TupleBoolBool>>,
) {
    rt::temp!(t, ParamGenerator<bool>);
    bool_(t.p());
    let a = t.live();
    rt::temp!(t_2, ParamGenerator<bool>);
    bool_(t_2.p());
    rt::temp!(t_3, CartesianProductHolderBool);
    combine::<ParamGenerator<bool>, TupleParamGeneratorParamGenerator<ParamGenerator<bool>, ParamGenerator<bool>>, _>(
        t_3.p(),
        a,
        t_2.live(),
    );
    t_3.live().to_param_generator_2(ret);
}

pub static GTEST_MEMORY_PROTECTION_PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_dummy() {
    *GTEST_MEMORY_PROTECTION_PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_DUMMY.p().m() = {
        UnitTest::get_instance().parameterized_test_registry().get_test_suite_pattern_holder_parameterized_memory_protection_test_with_signal_handling(Ptr::to(&mut rt::scoped(string::with_value(c"ParameterizedMemoryProtectionTestWithSignalHandling".p(), rt::zeroed!(allocator<i8>))).0), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/memory-protection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 208)).0)).add_test_suite_instantiation(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryProtection".p(), rt::zeroed!(allocator<i8>))).0), Some(gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_eval_generator_plain), Some(gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_eval_generate_name_plain), c"../../test/unittests/wasm/memory-protection-unittest.cc".p(), 208)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest {
    pub base: ParameterizedMemoryProtectionTestWithSignalHandling,
}

rt::derives!(ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, base: ParameterizedMemoryProtectionTestWithSignalHandling);

impl ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        // We must run in the "threadsafe" mode in order to make the spawned process
        // for the death test(s) re-execute the whole unit test up to the point of the
        // death test. Otherwise we would not really test the signal handling setup
        // that we use in the wild.
        // (see https://google.github.io/googletest/reference/assertions.html)
        let _cmp = cmp_eq_impl_str(c"threadsafe".p(), FLAGS_GTEST_DEATH_TEST_STYLE.p());
        rt::check!(_cmp, v8_fatal, c"\"threadsafe\" == ::testing::FLAGS_gtest_death_test_style");
        let write_in_signal_handler = *get_copy_bool_0_bool(WithParamInterface::<TupleBoolBool>::get_param());
        let open_write_scope = *get_copy_bool_1_bool(WithParamInterface::<TupleBoolBool>::get_param());
        self.compile_module();
        rt::object!(signal_handler_scope = SignalHandlerScope::construct());
        check_eq!(0, signal_handler_scope.num_handled_signals(), c"0 == signal_handler_scope.num_handled_signals()");
        pthread_kill(pthread_self(), 27);
        check_eq!(1, signal_handler_scope.num_handled_signals(), c"1 == signal_handler_scope.num_handled_signals()");
        let code_start_ptr = self.code().instructions().index(0);
        let code_start = *code_start_ptr;
        let _cmp = cmp_ne_impl_i32(0, code_start);
        rt::check!(_cmp, v8_fatal, c"0 != code_start");
        if write_in_signal_handler {
            signal_handler_scope.set_address_to_write_to_on_signal(code_start_ptr);
        }
        // If the signal handler writes to protected code we expect a crash.
        // An exception is M1, where an open scope still has an effect in the signal
        // handler.
        let expect_crash =
            write_in_signal_handler && self.code_is_protected() && ((!false && !false) || !open_write_scope);
        if expect_crash {
            // Avoid {ASSERT_DEATH_IF_SUPPORTED}, because it only accepts a regex as
            // second parameter, and not a matcher as {ASSERT_DEATH}.

            loop {
                if jump == 0 && always_true() {
                    // Check that the subprocess tried to write, but did not succeed.
                    // non-sanitizer builds:
                    // ASan:
                    // MSan:
                    // UBSan:
                    let mut gtest_dt = Ptr::<DeathTest>::null();
                    if {
                        rt::temp!(t, PolymorphicMatcher<EndsWithMatcher>);
                        ends_with::<18>(t.p(), Ptr::new(rt::literal(b"Writing to code.\n\0")));
                        let a = t.live();
                        rt::temp!(t_4, PolymorphicMatcher<HasSubstrMatcher>);
                        has_substr::<47>(
                            t_4.p(),
                            Ptr::new(rt::literal(b"Writing to code.\nAddressSanitizer:DEADLYSIGNAL\0")),
                        );
                        let a_2 = t_4.live();
                        rt::temp!(t_5, PolymorphicMatcher<HasSubstrMatcher>);
                        has_substr::<46>(
                            t_5.p(),
                            Ptr::new(rt::literal(b"Writing to code.\nMemorySanitizer:DEADLYSIGNAL\0")),
                        );
                        let a_3 = t_5.live();
                        rt::temp!(t_6, PolymorphicMatcher<HasSubstrMatcher>);
                        has_substr::<57>(
                            t_6.p(),
                            Ptr::new(rt::literal(b"Writing to code.\nUndefinedBehaviorSanitizer:DEADLYSIGNAL\0")),
                        );
                        rt::temp!(t_3, VariadicMatcher<TupleStringEndsWithMatcher>);
                        any_of_ends_with_matcher(t_3.p(), a, a_2, a_3, t_6.live());
                        rt::object!(MatcherString, t_2 = t_3.live().to_matcher_string());
                        rt::object!(MatcherString, t_7 = make_death_test_matcher_string_matcher(t_2));
                        !DeathTest::create(c"{ std::optional<CodeSpaceWriteScope> write_scope; if (open_write_scope) write_scope.emplace(); pthread_kill(pthread_self(), 27); base::OS::Sleep(base::TimeDelta::FromMilliseconds(10)); }".p(), t_7, c"../../test/unittests/wasm/memory-protection-unittest.cc".p(), 273, gtest_dt.p())
                    } {
                        jump = 1;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr =
                            rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                        match gtest_dt.assume_role() {
                            TestRole::OVERSEE_TEST => {
                                if !gtest_dt
                                    .cast::<DeathTestImpl>()
                                    .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                                {
                                    jump = 1;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    rt::scoped!(
                                        OptionalCodeSpaceWriteScope,
                                        write_scope = OptionalCodeSpaceWriteScope::new()
                                    );
                                    if open_write_scope {
                                        write_scope.emplace_0();
                                    }
                                    pthread_kill(pthread_self(), 27);
                                    OS::sleep(TimeDelta::from_milliseconds(10));
                                }
                                gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                            }
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/wasm/memory-protection-unittest.cc".p(),
                                273,
                                DeathTest::last_message()
                            )
                        );
                        t_2.assign(t);
                    }
                    return;
                }
                break;
            }
        } else {
            rt::scoped!(OptionalCodeSpaceWriteScope, write_scope = OptionalCodeSpaceWriteScope::new());
            if open_write_scope {
                write_scope.emplace_0();
            }
            // The signal handler does not write or code is not protected, hence this
            // should succeed.
            pthread_kill(pthread_self(), 27);
            check_eq!(
                2,
                signal_handler_scope.num_handled_signals(),
                c"2 == signal_handler_scope.num_handled_signals()"
            );
            let _cmp = cmp_eq_impl_i32(if write_in_signal_handler { 0 } else { code_start as i32 }, *code_start_ptr);
            rt::check!(_cmp, v8_fatal, c"write_in_signal_handler ? 0 : code_start == *code_start_ptr");
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() =
        ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest::add_to_registry();
}

impl ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest {
    #[inline]
    pub unsafe fn destroy(&self) { ParameterizedMemoryProtectionTestWithSignalHandling::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_parameterized_memory_protection_test_with_signal_handling(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"ParameterizedMemoryProtectionTestWithSignalHandling".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/memory-protection-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        210,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"ParameterizedMemoryProtectionTestWithSignalHandling".p(),
                c"TestSignalHandler".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, TupleBoolBool>>())
                        .cast::<TestMetaFactory<Self, TupleBoolBool>>(),
                    TestMetaFactory::<Self, TupleBoolBool>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/memory-protection-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        210,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        ParameterizedMemoryProtectionTestWithSignalHandling::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_TEST_SIGNAL_HANDLER_TEST_VTABLE
        ));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_TEST_SIGNAL_HANDLER_TEST_VTABLE,
            1
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTestVtable {
    pub destroy: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest),
    pub delete: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest),
    pub set_up: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest),
    pub tear_down: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest),
    pub test_body: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest),
    pub setup: unsafe fn(
        *mut ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_TEST_SIGNAL_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTestVtable>,
    rt::VTable<WithParamInterfaceVtable<TupleBoolBool>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MemoryProtectionTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleBoolBool> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
                        base.base_with_param_interface
                    ))
                    .cast::<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
                        base.base_with_param_interface
                    ))
                    .cast::<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));
