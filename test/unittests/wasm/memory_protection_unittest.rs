// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/memory-protection-unittest.cc

use crate::imports::{pthread_kill, pthread_self, sigemptyset, stderr};
use crate::include::v8_metrics::RecorderContextId;
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrMemoryProtectionTestCodeNotWritableAfterCompilationTest,
    UniquePtrMemoryProtectionTestCodeNotWritableAfterScopeTest,
    UniquePtrMemoryProtectionTestCodeWritableWithinScopeTest, allocator, eq_x, make_unique, shared_ptr,
};
use crate::lib::optional::{OptionalMoveBaseCodeSpaceWriteScope, optional_2};
use crate::lib::string::{add_move_str, basic_string};
use crate::lib::tuple::{TupleFnBool, get_0_tuple_ref, get_1_tuple_ref, get_t_0_tuple_2, get_t_1_tuple_2};
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::logging::{
    check, check_eq, check_implies, check_not_null, check_null, cmp_eq_impl_ptr_2, cmp_ne_impl_i32, v8_fatal,
};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_array};
use crate::src::base::vector::ConstVector;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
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
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_i32_2, cmp_eq_impl_str};
use crate::test_::unittests::copies::lib::tuple::make_tuple_bool;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher, HasSubstrMatcher, VariadicMatcherAnyOfMatcherImpl,
    any_of_string_ends_with_matcher_polymorphic_matcher,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_memory_protection_test;
use crate::test_::unittests::test_utils::WithInternalIsolateMixinTestWithContext;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{ends_with, has_substr};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterfaceBool,
    WithParamInterfaceVtableBool,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{MatcherString, PolymorphicMatcher};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{bool_, combine};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
    make_death_test_matcher_string_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolderBoolParamGenerator, ParamGenerator, ParamGeneratorBool,
    ParameterizedTestSuiteInfoParameterizedMemoryProtectionTestWithSignalHandling, ParameterizedTestSuiteRegistry,
    TestMetaFactoryBaseBool, TestMetaFactoryParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
    TestParamInfoBool,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, FLAGS_GTEST_DEATH_TEST_STYLE, ForkingDeathTest, exited_unsuccessfully,
};
use rt::offset_of;

// TODO(clemensb): Extend this to other OSes.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
    pub native_module: shared_ptr<NativeModule>,
    pub code_refs: WasmCodeRefScope,
    pub code: *mut WasmCode,
}

impl MemoryProtectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) = &raw const MEMORY_PROTECTION_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).native_module = <shared_ptr<NativeModule>>::new();
        WasmCodeRefScope::construct(&raw mut (*this).code_refs);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MEMORY_PROTECTION_TEST_VTABLE.0.0.slots as *const rt::Table;
        WasmCodeRefScope::destroy(&raw mut (*this).code_refs);
        <shared_ptr<NativeModule>>::destroy(&raw mut (*this).native_module);
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, false);
        // The key is initially write-protected.
        check_implies!(
            WasmCodeManager::has_memory_protection_key_support(),
            !WasmCodeManager::memory_protection_key_writable(),
            c"WasmCodeManager::HasMemoryProtectionKeySupport() implies !WasmCodeManager::MemoryProtectionKeyWritable()"
        );
    }

    #[inline]
    pub unsafe fn compile_module(this: *mut Self) {
        rt::check!(
            eq_x::<NativeModule>((*this).native_module, std::ptr::null_mut::<rt::c_void>()),
            v8_fatal,
            c"(native_module_) == nullptr"
        );
        <shared_ptr<NativeModule>>::assign_move(
            &raw mut (*this).native_module,
            &mut rt::scoped(Self::compile_native_module(this)).0,
        );
        (*this).code = NativeModule::get_code((*this).native_module.arrow(), 0);
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut WasmCode { (*this).code }

    #[inline]
    pub unsafe fn code_is_protected(this: *mut Self) -> bool { Self::uses_pku(this) }

    #[inline]
    pub unsafe fn write_to_code(this: *mut Self) { *WasmCode::instructions((*this).code).index(0) = 0; }

    #[inline]
    pub unsafe fn assert_code_eventually_protected(this: *mut Self) {
        let mut jump: i32 = 0;
        if !Self::code_is_protected(this) {
            // Without protection, writing to code should always work.
            Self::write_to_code(this);
            return;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"{ WriteToCode(); base::OS::Sleep(base::TimeDelta::FromMilliseconds(10)); }".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                        66,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                Self::write_to_code(this);
                                OS::sleep(TimeDelta::from_milliseconds(10));
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                        66,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }

    #[inline]
    pub unsafe fn uses_pku(this: *mut Self) -> bool {
        // M1 always uses MAP_JIT.
        WasmCodeManager::has_memory_protection_key_support()
    }

    #[inline]
    pub unsafe fn compile_native_module(this: *mut Self) -> shared_ptr<NativeModule> {
        // Define the bytes for a module with a single empty function.
        rt::local!(bytes, UniqueArray<u8, *const u8>);
        {
            rt::temp!(t, UniqueArray<u8>);
            unique_copy_of_array::<u8, 24>(t.p(), MODULE_BYTES.p());
            UniqueArray::<u8, *const u8>::construct_2(bytes, t.live());
        }
        let _bytes = rt::guard(bytes);
        let mut detected_features = WasmDetectedFeatures::new();
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module(
                WasmEnabledFeatures::all(),
                ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(bytes)),
                false,
                &raw mut detected_features
            )
        );
        check!(Result::<shared_ptr<WasmModule>>::ok(result), c"result.ok()");
        rt::object!(
            thrower = ErrorThrower::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                rt::EMPTY.as_ptr()
            )
        );
        let no_compilation_id: i32 = 0;
        let no_profile_information: *mut ProfileInformation = std::ptr::null_mut::<ProfileInformation>();
        let mut native_module: shared_ptr<NativeModule> = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            compile_to_native_module(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
                WasmEnabledFeatures::all(),
                detected_features,
                {
                    CompileTimeImports::construct(t.p());
                    t.live()
                },
                thrower,
                shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr_move(
                    Result::<shared_ptr<WasmModule>>::value_mut(result),
                ),
                {
                    UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                    t_2.live()
                },
                no_compilation_id,
                RecorderContextId::empty(),
                no_profile_information,
            )
        };
        let _native_module = rt::guard(&raw mut native_module);
        check!(!ErrorThrower::error(thrower), c"!thrower.error()");
        rt::check!(
            !eq_x::<NativeModule>(native_module, std::ptr::null_mut::<rt::c_void>()),
            v8_fatal,
            c"(native_module) != nullptr"
        );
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
        type_info: std::ptr::null(),
        slots: MemoryProtectionTestVtable {
            destroy: MemoryProtectionTest::destroy,
            delete: |p0| unsafe {
                MemoryProtectionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: MemoryProtectionTest::set_up,
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTestCodeNotWritableAfterCompilationTest {
    pub base: MemoryProtectionTest,
}

impl MemoryProtectionTestCodeNotWritableAfterCompilationTest {
    pub unsafe fn test_body(this: *mut Self) {
        MemoryProtectionTest::compile_module(this as *mut MemoryProtectionTest);
        MemoryProtectionTest::assert_code_eventually_protected(this as *mut MemoryProtectionTest);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryProtectionTestCodeNotWritableAfterCompilationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryProtectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodeNotWritableAfterCompilation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_memory_protection_test(),
            SuiteApiResolver::<MemoryProtectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<MemoryProtectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrMemoryProtectionTestCodeNotWritableAfterCompilationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryProtectionTestCodeNotWritableAfterCompilationTest>>(TestFactoryImplVtable::<MemoryProtectionTestCodeNotWritableAfterCompilationTest>::new_memory_protection_test_code_not_writable_after_compilation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryProtectionTestCodeNotWritableAfterCompilationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemoryProtectionTest::construct(this as *mut MemoryProtectionTest);
        *(this as *mut *const rt::Table) =
            &raw const MEMORY_PROTECTION_TEST_CODE_NOT_WRITABLE_AFTER_COMPILATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemoryProtectionTest::destroy(this as *mut MemoryProtectionTest); }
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
    type_info: std::ptr::null(),
    slots: MemoryProtectionTestCodeNotWritableAfterCompilationTestVtable {
        destroy: MemoryProtectionTestCodeNotWritableAfterCompilationTest::destroy,
        delete: |p0| unsafe {
            MemoryProtectionTestCodeNotWritableAfterCompilationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { MemoryProtectionTest::set_up(p0 as *mut MemoryProtectionTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryProtectionTestCodeNotWritableAfterCompilationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTestCodeWritableWithinScopeTest {
    pub base: MemoryProtectionTest,
}

impl MemoryProtectionTestCodeWritableWithinScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        MemoryProtectionTest::compile_module(this as *mut MemoryProtectionTest);
        rt::object!(write_scope = CodeSpaceWriteScope::construct());
        MemoryProtectionTest::write_to_code(this as *mut MemoryProtectionTest);
    }
}

pub static MEMORY_PROTECTION_TEST_CODE_WRITABLE_WITHIN_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_memory_protection_test_code_writable_within_scope_test_test_info() {
    *MEMORY_PROTECTION_TEST_CODE_WRITABLE_WITHIN_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryProtectionTestCodeWritableWithinScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryProtectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodeWritableWithinScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    116,
                );
                t_2.live()
            },
            get_type_id_memory_protection_test(),
            SuiteApiResolver::<MemoryProtectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<MemoryProtectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                116,
            ),
            UniquePtrMemoryProtectionTestCodeWritableWithinScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryProtectionTestCodeWritableWithinScopeTest>>(TestFactoryImplVtable::<MemoryProtectionTestCodeWritableWithinScopeTest>::new_memory_protection_test_code_writable_within_scope_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryProtectionTestCodeWritableWithinScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemoryProtectionTest::construct(this as *mut MemoryProtectionTest);
        *(this as *mut *const rt::Table) =
            &raw const MEMORY_PROTECTION_TEST_CODE_WRITABLE_WITHIN_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemoryProtectionTest::destroy(this as *mut MemoryProtectionTest); }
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
    type_info: std::ptr::null(),
    slots: MemoryProtectionTestCodeWritableWithinScopeTestVtable {
        destroy: MemoryProtectionTestCodeWritableWithinScopeTest::destroy,
        delete: |p0| unsafe {
            MemoryProtectionTestCodeWritableWithinScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { MemoryProtectionTest::set_up(p0 as *mut MemoryProtectionTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryProtectionTestCodeWritableWithinScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTestCodeNotWritableAfterScopeTest {
    pub base: MemoryProtectionTest,
}

impl MemoryProtectionTestCodeNotWritableAfterScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        MemoryProtectionTest::compile_module(this as *mut MemoryProtectionTest);
        {
            rt::object!(write_scope = CodeSpaceWriteScope::construct());
            MemoryProtectionTest::write_to_code(this as *mut MemoryProtectionTest);
        }
        MemoryProtectionTest::assert_code_eventually_protected(this as *mut MemoryProtectionTest);
    }
}

pub static MEMORY_PROTECTION_TEST_CODE_NOT_WRITABLE_AFTER_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_memory_protection_test_code_not_writable_after_scope_test_test_info() {
    *MEMORY_PROTECTION_TEST_CODE_NOT_WRITABLE_AFTER_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryProtectionTestCodeNotWritableAfterScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryProtectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodeNotWritableAfterScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            get_type_id_memory_protection_test(),
            SuiteApiResolver::<MemoryProtectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<MemoryProtectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                122,
            ),
            UniquePtrMemoryProtectionTestCodeNotWritableAfterScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryProtectionTestCodeNotWritableAfterScopeTest>>(TestFactoryImplVtable::<MemoryProtectionTestCodeNotWritableAfterScopeTest>::new_memory_protection_test_code_not_writable_after_scope_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryProtectionTestCodeNotWritableAfterScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemoryProtectionTest::construct(this as *mut MemoryProtectionTest);
        *(this as *mut *const rt::Table) =
            &raw const MEMORY_PROTECTION_TEST_CODE_NOT_WRITABLE_AFTER_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemoryProtectionTest::destroy(this as *mut MemoryProtectionTest); }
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
    type_info: std::ptr::null(),
    slots: MemoryProtectionTestCodeNotWritableAfterScopeTestVtable {
        destroy: MemoryProtectionTestCodeNotWritableAfterScopeTest::destroy,
        delete: |p0| unsafe {
            MemoryProtectionTestCodeNotWritableAfterScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { MemoryProtectionTest::set_up(p0 as *mut MemoryProtectionTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryProtectionTestCodeNotWritableAfterScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedMemoryProtectionTestWithSignalHandling {
    pub base_memory_protection_test: MemoryProtectionTest,
    pub base_with_param_interface: WithParamInterfaceBool,
}

impl ParameterizedMemoryProtectionTestWithSignalHandling {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemoryProtectionTest::construct(this as *mut MemoryProtectionTest);
        (*this).base_with_param_interface = WithParamInterfaceBool::new();
        *(this as *mut *const rt::Table) =
            &raw const PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterfaceBool::destroy(&raw mut (*this).base_with_param_interface);
        MemoryProtectionTest::destroy(this as *mut MemoryProtectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandlerScope {
    pub old_signal_handler: sigaction,
    pub handled_signals: i32,
    pub code_address: *mut u8,
}

impl SignalHandlerScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).handled_signals = 0;
        (*this).code_address = std::ptr::null_mut::<u8>();
        check_null!(*CURRENT_HANDLER_SCOPE.p(), c"(current_handler_scope_) == nullptr");
        *CURRENT_HANDLER_SCOPE.p() = this;
        rt::local!(sa, sigaction);
        *(*sa).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(Self::handle_signal as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*sa).sa_mask);
        (*sa).sa_flags = 0x10000000 | 4 | 0x08000000;
        check_eq!(
            0,
            rt::sigaction(27i32, sa as *const rt::c_void, &raw mut (*this).old_signal_handler as *mut rt::c_void),
            c"0 == sigaction(27, &sa, &old_signal_handler_)"
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let _cmp = cmp_eq_impl_ptr_2::<Self>(*CURRENT_HANDLER_SCOPE.p(), this);
        rt::check!(_cmp, v8_fatal, c"current_handler_scope_ == this");
        *CURRENT_HANDLER_SCOPE.p() = std::ptr::null_mut::<Self>();
        rt::sigaction(
            27i32,
            &raw const (*this).old_signal_handler as *const rt::c_void,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn set_address_to_write_to_on_signal(this: *mut Self, address: *mut u8) {
        check_null!((*this).code_address, c"(code_address_) == nullptr");
        check_not_null!(address, c"(address) != nullptr");
        (*this).code_address = address;
    }

    #[inline]
    pub unsafe fn num_handled_signals(this: *const Self) -> i32 { (*this).handled_signals }

    #[inline]
    pub unsafe fn handle_signal(signal: i32, p2: *mut siginfo_t, p3: *mut rt::c_void) {
        // We execute on POSIX only, so we just directly use {printf} and friends.
        if signal == 27 {
            rt::printf(c"Handled SIGPROF.\n".as_ptr(), rt::va!());
        } else {
            rt::printf(c"Handled unknown signal: %d.\n".as_ptr(), rt::va!(signal));
        }
        check_not_null!(*CURRENT_HANDLER_SCOPE.p(), c"(current_handler_scope_) != nullptr");
        let p = &raw mut (**CURRENT_HANDLER_SCOPE.p()).handled_signals;
        *p = (*p).wrapping_add(1);
        let write_address = (**CURRENT_HANDLER_SCOPE.p()).code_address;
        if !write_address.is_null() {
            // Print to the error output such that we can check against this message
            // in the ASSERT_DEATH_IF_SUPPORTED below.
            rt::fprintf(*stderr.p(), c"Writing to code.\n".as_ptr(), rt::va!());
            // This write will crash if code is protected.
            *write_address = 0;
            rt::fprintf(*stderr.p(), c"Successfully wrote to code.\n".as_ptr(), rt::va!());
        }
    }
}

impl rt::Destroy for SignalHandlerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SignalHandlerScope) { SignalHandlerScope::destroy(this) }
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
    rt::VTable<WithParamInterfaceVtableBool>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterizedMemoryProtectionTestWithSignalHandlingVtable {
            destroy: ParameterizedMemoryProtectionTestWithSignalHandling::destroy,
            delete: |p0| unsafe {
                ParameterizedMemoryProtectionTestWithSignalHandling::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MemoryProtectionTest::set_up(p0 as *mut MemoryProtectionTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ParameterizedMemoryProtectionTestWithSignalHandling, base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtableBool {
            destroy: |p0| unsafe {
                ParameterizedMemoryProtectionTestWithSignalHandling::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(ParameterizedMemoryProtectionTestWithSignalHandling, base_with_param_interface))
                        as *mut ParameterizedMemoryProtectionTestWithSignalHandling,
                )
            },
            delete: |p0| unsafe {
                ParameterizedMemoryProtectionTestWithSignalHandling::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(ParameterizedMemoryProtectionTestWithSignalHandling, base_with_param_interface))
                        as *mut ParameterizedMemoryProtectionTestWithSignalHandling,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(ParameterizedMemoryProtectionTestWithSignalHandling, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static CURRENT_HANDLER_SCOPE: rt::Global<*mut SignalHandlerScope> =
    rt::Global::new(std::ptr::null_mut::<SignalHandlerScope>());

pub unsafe fn print_memory_protection_and_signal_handling_test_param(
    ret: *mut basic_string<i8>,
    mut info: TestParamInfoBool,
) {
    let write_in_signal_handler = *get_0_tuple_ref::<bool, bool>(&raw mut info.param);
    let open_write_scope = *get_1_tuple_ref::<bool, bool>(&raw mut info.param);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            t_2.p(),
            {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    if write_in_signal_handler { c"Write".as_ptr() } else { c"NoWrite".as_ptr() },
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            },
            c"_".as_ptr(),
        );
        add_move_str(ret, t_2.live(), if open_write_scope { c"WithScope".as_ptr() } else { c"NoScope".as_ptr() });
    }
}

pub unsafe fn gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfoBool,
) {
    if always_false() {
        let mut t = rt::room!(TupleFnBool);
        {
            rt::temp!(t_2, ParamGenerator<bool>);
            rt::temp!(t_3, ParamGenerator<bool>);
            rt::temp!(t_4, CartesianProductHolderBoolParamGenerator);
            combine::<ParamGenerator<bool>, ParamGenerator<bool>, *const ParamGenerator<bool>>(
                t_4.p(),
                {
                    bool_(t_2.p());
                    t_2.live()
                },
                {
                    bool_(t_3.p());
                    t_3.live()
                },
            );
            make_tuple_bool(&raw mut t, t_4.live(), Some(print_memory_protection_and_signal_handling_test_param));
        }
        let _t = rt::guard(&raw mut t);
    }
    print_memory_protection_and_signal_handling_test_param(ret, *info);
}

pub unsafe fn gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_eval_generator_(
    ret: *mut ParamGeneratorBool,
) {
    {
        rt::temp!(t, ParamGenerator<bool>);
        rt::temp!(t_2, ParamGenerator<bool>);
        rt::temp!(t_3, CartesianProductHolderBoolParamGenerator);
        combine::<ParamGenerator<bool>, ParamGenerator<bool>, *const ParamGenerator<bool>>(
            t_3.p(),
            {
                bool_(t.p());
                t.live()
            },
            {
                bool_(t_2.p());
                t_2.live()
            },
        );
        CartesianProductHolderBoolParamGenerator::to_bool_tuple_param_generator(ret, t_3.live());
    }
}

pub static GTEST_MEMORY_PROTECTION_PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_dummy() {
    *GTEST_MEMORY_PROTECTION_PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoParameterizedMemoryProtectionTestWithSignalHandling::add_test_suite_instantiation(ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_parameterized_memory_protection_test_with_signal_handling(UnitTest::parameterized_test_registry(UnitTest::get_instance()), {
            <basic_string<i8>>::construct_with_s(t.p(), c"ParameterizedMemoryProtectionTestWithSignalHandling".as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        }, {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 208);
            t_2.live()
        }), {
            <basic_string<i8>>::construct_with_s(t_4.p(), c"MemoryProtection".as_ptr(), rt::zeroed!(allocator<i8>));
            t_4.live()
        }, Some(gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_eval_generator_), Some(gtest_memory_protection_parameterized_memory_protection_test_with_signal_handling_eval_generate_name_), c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(), 208)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest {
    pub base: ParameterizedMemoryProtectionTestWithSignalHandling,
}

impl ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        // We must run in the "threadsafe" mode in order to make the spawned process
        // for the death test(s) re-execute the whole unit test up to the point of the
        // death test. Otherwise we would not really test the signal handling setup
        // that we use in the wild.
        // (see https://google.github.io/googletest/reference/assertions.html)
        let _cmp = cmp_eq_impl_str(c"threadsafe".as_ptr(), FLAGS_GTEST_DEATH_TEST_STYLE.p());
        rt::check!(_cmp, v8_fatal, c"\"threadsafe\" == ::testing::FLAGS_gtest_death_test_style");
        let write_in_signal_handler = *get_t_0_tuple_2::<bool, bool>(WithParamInterfaceBool::get_param());
        let open_write_scope = *get_t_1_tuple_2::<bool, bool>(WithParamInterfaceBool::get_param());
        MemoryProtectionTest::compile_module(this as *mut MemoryProtectionTest);
        rt::object!(signal_handler_scope = SignalHandlerScope::construct());
        check_eq!(
            0,
            SignalHandlerScope::num_handled_signals(signal_handler_scope),
            c"0 == signal_handler_scope.num_handled_signals()"
        );
        pthread_kill(pthread_self(), 27);
        check_eq!(
            1,
            SignalHandlerScope::num_handled_signals(signal_handler_scope),
            c"1 == signal_handler_scope.num_handled_signals()"
        );
        let code_start_ptr =
            WasmCode::instructions(MemoryProtectionTest::code(this as *const MemoryProtectionTest)).index(0);
        let code_start = *code_start_ptr;
        let _cmp = cmp_ne_impl_i32::<u8>(0, code_start);
        rt::check!(_cmp, v8_fatal, c"0 != code_start");
        if write_in_signal_handler {
            SignalHandlerScope::set_address_to_write_to_on_signal(signal_handler_scope, code_start_ptr);
        }
        // If the signal handler writes to protected code we expect a crash.
        // An exception is M1, where an open scope still has an effect in the signal
        // handler.
        let expect_crash = write_in_signal_handler
            && MemoryProtectionTest::code_is_protected(this as *mut MemoryProtectionTest)
            && ((!false && !false) || !open_write_scope);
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
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t, PolymorphicMatcher<EndsWithMatcher>);
                        rt::temp!(t_4, PolymorphicMatcher<HasSubstrMatcher>);
                        rt::temp!(t_5, PolymorphicMatcher<HasSubstrMatcher>);
                        rt::temp!(t_6, PolymorphicMatcher<HasSubstrMatcher>);
                        rt::temp!(t_3, VariadicMatcherAnyOfMatcherImpl);
                        rt::temp!(t_2, MatcherString);
                        rt::temp!(t_7, MatcherString);
                        !DeathTest::create(c"{ std::optional<CodeSpaceWriteScope> write_scope; if (open_write_scope) write_scope.emplace(); pthread_kill(pthread_self(), 27); base::OS::Sleep(base::TimeDelta::FromMilliseconds(10)); }".as_ptr(), {
                            make_death_test_matcher_string_matcher(t_7.p(), {
                                VariadicMatcherAnyOfMatcherImpl::to_string_matcher(t_2.p(), {
                                    any_of_string_ends_with_matcher_polymorphic_matcher(t_3.p(), {
                                        ends_with::<18>(t.p(), rt::literal(b"Writing to code.\n\0"));
                                        t.live()
                                    }, {
                                        has_substr::<47>(t_4.p(), rt::literal(b"Writing to code.\nAddressSanitizer:DEADLYSIGNAL\0"));
                                        t_4.live()
                                    }, {
                                        has_substr::<46>(t_5.p(), rt::literal(b"Writing to code.\nMemorySanitizer:DEADLYSIGNAL\0"));
                                        t_5.live()
                                    }, {
                                        has_substr::<57>(t_6.p(), rt::literal(b"Writing to code.\nUndefinedBehaviorSanitizer:DEADLYSIGNAL\0"));
                                        t_6.live()
                                    });
                                    t_3.live()
                                });
                                t_2.live()
                            });
                            t_7.live()
                        }, c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(), 273, &raw mut gtest_dt)
                    } {
                        jump = 1;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                        match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                            gtest_dt,
                        )) {
                            TestRole::OVERSEE_TEST => {
                                if !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    {
                                        rt::scoped!(optional_2<CodeSpaceWriteScope, OptionalMoveBaseCodeSpaceWriteScope>, write_scope = optional_2::<CodeSpaceWriteScope, OptionalMoveBaseCodeSpaceWriteScope>::new());
                                        if open_write_scope {
                                            optional_2::<CodeSpaceWriteScope, OptionalMoveBaseCodeSpaceWriteScope>::emplace_0_3(&raw mut write_scope);
                                        }
                                        pthread_kill(pthread_self(), 27);
                                        OS::sleep(TimeDelta::from_milliseconds(10));
                                    }
                                }
                                DeathTestImpl::abort(
                                    gtest_dt as *mut DeathTestImpl,
                                    DeathTestAbortReason::TEST_DID_NOT_DIE,
                                );
                            }
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                            273,
                            DeathTest::last_message(),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
                break;
            }
        } else {
            rt::scoped!(optional_2<CodeSpaceWriteScope, OptionalMoveBaseCodeSpaceWriteScope>, write_scope = optional_2::<CodeSpaceWriteScope, OptionalMoveBaseCodeSpaceWriteScope>::new());
            if open_write_scope {
                optional_2::<CodeSpaceWriteScope, OptionalMoveBaseCodeSpaceWriteScope>::emplace_0_3(
                    &raw mut write_scope,
                );
            }
            // The signal handler does not write or code is not protected, hence this
            // should succeed.
            pthread_kill(pthread_self(), 27);
            check_eq!(
                2,
                SignalHandlerScope::num_handled_signals(signal_handler_scope),
                c"2 == signal_handler_scope.num_handled_signals()"
            );
            let _cmp = cmp_eq_impl_i32_2(if write_in_signal_handler { 0 } else { code_start as i32 }, *code_start_ptr);
            rt::check!(_cmp, v8_fatal, c"write_in_signal_handler ? 0 : code_start == *code_start_ptr");
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() =
        ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest::add_to_registry();
}

impl ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ParameterizedMemoryProtectionTestWithSignalHandling::destroy(
            this as *mut ParameterizedMemoryProtectionTestWithSignalHandling,
        );
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoParameterizedMemoryProtectionTestWithSignalHandling::add_test_pattern(ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_parameterized_memory_protection_test_with_signal_handling(UnitTest::parameterized_test_registry(UnitTest::get_instance()), {
                <basic_string<i8>>::construct_with_s(t.p(), c"ParameterizedMemoryProtectionTestWithSignalHandling".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }, {
                CodeLocation::construct(t_2.p(), {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 210);
                t_2.live()
            }), c"ParameterizedMemoryProtectionTestWithSignalHandling".as_ptr(), c"TestSignalHandler".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactoryParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest>()) as *mut TestMetaFactoryParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, TestMetaFactoryParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest::new()) as *mut TestMetaFactoryBaseBool, {
                CodeLocation::construct(t_5.p(), {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                }, 210);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParameterizedMemoryProtectionTestWithSignalHandling::construct(
            this as *mut ParameterizedMemoryProtectionTestWithSignalHandling,
        );
        *(this as *mut *const rt::Table) =
            &raw const PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_TEST_SIGNAL_HANDLER_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_TEST_SIGNAL_HANDLER_TEST_VTABLE
                .0
                .1
                .slots as *const rt::Table;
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
    rt::VTable<WithParamInterfaceVtableBool>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTestVtable {
            destroy: ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest::destroy,
            delete: |p0| unsafe {
                ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MemoryProtectionTest::set_up(p0 as *mut MemoryProtectionTest) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtableBool {
            destroy: |p0| unsafe {
                ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
                        base.base_with_param_interface
                    ),
                )
                    as *mut ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest)
            },
            delete: |p0| unsafe {
                ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
                        base.base_with_param_interface
                    ),
                )
                    as *mut ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));
