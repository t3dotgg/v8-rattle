// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/memory-protection-unittest.cc

use crate::imports::{pthread_kill, pthread_self, sigemptyset, stderr};
use crate::include::v8_metrics::Recorder_ContextId;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{op_eq_NativeModule, shared_ptr_NativeModule, shared_ptr_const_WasmModule};
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string};
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::{UniqueArray_const_u8, UniqueArray_u8};
use crate::src::base::vector::Vector_const_u8;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::wasm::code_space_access::CodeSpaceWriteScope;
use crate::src::wasm::module_compiler::CompileToNativeModule;
use crate::src::wasm::module_decoder::DecodeWasmModule;
use crate::src::wasm::pgo::ProfileInformation;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeManager, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    kCodeSectionCode, kFunctionSectionCode, kTypeSectionCode, kWasmFunctionTypeCode, kWasmMagic, kWasmVersion,
};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_opcodes::kExprEnd;
use crate::src::wasm::wasm_result::{ErrorThrower, Result__shared_ptr_WasmModule};
use crate::test_::shared::copies::src::base::logging::{CmpEQImpl_const_i8_ptr_string_ref, CmpEQImpl_i32_u8};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_2481, make_unique_7ad5, make_unique_815f, unique_ptr_1c10, unique_ptr_3a5b, unique_ptr_DeathTest,
    unique_ptr_c6fd,
};
use crate::test_::unittests::copies::lib::__optional::optional::optional_CodeSpaceWriteScope;
use crate::test_::unittests::copies::lib::tuple::{
    get_0_bool_bool, get_0_bool_bool_1094, get_1_bool_bool, get_1_bool_bool_1094, make_tuple_17b5, tuple_b129,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_a035, CmpNEImpl_i32_u8};
use crate::test_::unittests::copies::src::base::unique_array::base_UniqueCopyOf_u8_array_u8_array_ref_189_b0209;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnyOf_22a8, VariadicMatcher_AnyOfMatcherImpl_a380, testing_EndsWith_i8_array_i8_array_ref_5026_67bad,
    testing_HasSubstr_i8_array_i8_array_ref_5009_3b7bf, testing_HasSubstr_i8_array_i8_array_ref_5009_7ce60,
    testing_HasSubstr_i8_array_i8_array_ref_5009_bff40,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    WithParamInterface_tuple_bool_bool, WithParamInterface_tuple_bool_bool_vtable,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    PolymorphicMatcher_EndsWithMatcher_string, PolymorphicMatcher_HasSubstrMatcher_string,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_MemoryProtectionTest, SuiteApiResolver_MemoryProtectionTest,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{CartesianProductHolder_bf7d,
    ParamGenerator_bool, ParamGenerator_tuple_bool_bool, ParameterizedTestSuiteInfo_b4c7, TestMetaFactoryBase_tuple_bool_bool,
TestMetaFactory_ad8d, TestParamInfo_tuple_bool_bool};
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{Bool, Combine_b8b1};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
    MakeDeathTestMatcher_Matcher_string_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    AlwaysFalse, CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteRegistry;
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, FLAGS_gtest_death_test_style, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTest {
    pub base: TestWithNativeContext,
    pub native_module_: shared_ptr_NativeModule,
    pub code_refs_: WasmCodeRefScope,
    pub code_: *mut WasmCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTest_vtable {
    pub destroy: unsafe fn(*mut MemoryProtectionTest),
    pub delete: unsafe fn(*mut MemoryProtectionTest),
    pub SetUp: unsafe fn(*mut MemoryProtectionTest),
    pub TearDown: unsafe fn(*mut MemoryProtectionTest),
    pub TestBody: unsafe fn(*mut MemoryProtectionTest),
    pub Setup: unsafe fn(*mut MemoryProtectionTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryProtectionTest_VTABLE: rt::Const<(rt::VTable<MemoryProtectionTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryProtectionTest_vtable {
            destroy: MemoryProtectionTest::dtor,
            delete: |p0| unsafe {
                MemoryProtectionTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: MemoryProtectionTest::SetUp,
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemoryProtectionTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = &raw const MemoryProtectionTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).native_module_ = shared_ptr_NativeModule::new();
        WasmCodeRefScope::ctor(&raw mut (*this).code_refs_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MemoryProtectionTest_VTABLE.0.0.slots as *const rt::Table;
        WasmCodeRefScope::dtor(&raw mut (*this).code_refs_);
        shared_ptr_NativeModule::dtor(&raw mut (*this).native_module_);
        TestWithNativeContext::dtor(this as *mut TestWithNativeContext);
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).wasm_lazy_compilation, false);
        rt::check!(
            !WasmCodeManager::HasMemoryProtectionKeySupport() || !WasmCodeManager::MemoryProtectionKeyWritable(),
            V8_Fatal,
            c"WasmCodeManager::HasMemoryProtectionKeySupport() implies !WasmCodeManager::MemoryProtectionKeyWritable()"
        );
    }

    #[inline]
    pub unsafe fn CompileModule(this: *mut Self) {
        rt::check!(
            op_eq_NativeModule((*this).native_module_, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(native_module_) == nullptr"
        );
        shared_ptr_NativeModule::__Cr_op_assign_shared_ptr_NativeModule_ref_b74f8(
            &raw mut (*this).native_module_,
            &mut rt::scoped(Self::CompileNativeModule(this)).0,
        );
        (*this).code_ = NativeModule::GetCode((*this).native_module_.op_arrow(), 0);
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut WasmCode { (*this).code_ }

    #[inline]
    pub unsafe fn code_is_protected(this: *mut Self) -> bool { Self::uses_pku(this) }

    #[inline]
    pub unsafe fn WriteToCode(this: *mut Self) { *WasmCode::instructions((*this).code_).op_index(0) = 0; }

    #[inline]
    pub unsafe fn AssertCodeEventuallyProtected(this: *mut Self) {
        let mut jump: i32 = 0;
        if !Self::code_is_protected(this) {
            // Without protection, writing to code should always work.
            Self::WriteToCode(this);
            return;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"{ WriteToCode(); base::OS::Sleep(base::TimeDelta::FromMilliseconds(10)); }".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                Self::WriteToCode(this);
                                OS::Sleep(TimeDelta::FromMilliseconds(10));
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                        66,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }

    #[inline]
    pub unsafe fn uses_pku(this: *mut Self) -> bool {
        // M1 always uses MAP_JIT.
        WasmCodeManager::HasMemoryProtectionKeySupport()
    }

    #[inline]
    pub unsafe fn CompileNativeModule(this: *mut Self) -> shared_ptr_NativeModule {
        // Define the bytes for a module with a single empty function.
        let mut bytes = rt::room!(UniqueArray_const_u8);
        {
            rt::temp!(t_1, UniqueArray_u8);
            base_UniqueCopyOf_u8_array_u8_array_ref_189_b0209(
                t_1.p(),
                MemoryProtectionTest_CompileNativeModule_module_bytes.p(),
            );
            UniqueArray_const_u8::ctor_u8(&raw mut bytes, t_1.live());
        }
        let _bytes = rt::guard(&raw mut bytes);
        let mut detected_features = WasmDetectedFeatures::new();
        let mut result = rt::room!(Result__shared_ptr_WasmModule);
        DecodeWasmModule(
            &raw mut result,
            WasmEnabledFeatures::All(),
            Vector_const_u8::new_const_u8_18446744073709551615(UniqueArray_const_u8::as_span(&raw const bytes)),
            false,
            &raw mut detected_features,
        );
        let _result = rt::guard(&raw mut result);
        rt::check!(Result__shared_ptr_WasmModule::ok(&raw const result), V8_Fatal, c"result.ok()");
        let mut thrower = rt::room!(ErrorThrower);
        ErrorThrower::ctor(
            &raw mut thrower,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            rt::EMPTY.as_ptr(),
        );
        let _thrower = rt::guard(&raw mut thrower);
        let kNoCompilationId: i32 = 0;
        let kNoProfileInformation: *mut ProfileInformation = std::ptr::null_mut::<ProfileInformation>();
        let mut native_module: shared_ptr_NativeModule = {
            rt::temp!(t_2, CompileTimeImports);
            rt::temp!(t_3, UniqueArray_const_u8);
            CompileToNativeModule(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                WasmEnabledFeatures::All(),
                detected_features,
                {
                    CompileTimeImports::ctor(t_2.p());
                    t_2.live()
                },
                &raw mut thrower,
                shared_ptr_const_WasmModule::new_WasmModule_0_418(Result__shared_ptr_WasmModule::value(
                    &raw mut result,
                )),
                {
                    UniqueArray_const_u8::ctor_const_u8(t_3.p(), &raw mut bytes);
                    t_3.live()
                },
                kNoCompilationId,
                Recorder_ContextId::Empty(),
                kNoProfileInformation,
            )
        };
        let _native_module = rt::guard(&raw mut native_module);
        rt::check!(!ErrorThrower::error(&raw const thrower), V8_Fatal, c"!thrower.error()");
        rt::check!(
            !op_eq_NativeModule(native_module, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(native_module) != nullptr"
        );
        _native_module.forget();
        native_module
    }
}

// Define the bytes for a module with a single empty function.
pub static MemoryProtectionTest_CompileNativeModule_module_bytes: rt::Const<[u8; 24]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    4,
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    0,
    0,
    kFunctionSectionCode as u8,
    2,
    1 & ((1 << 7) - 1),
    0 & ((1 << 7) - 1),
    kCodeSectionCode as u8,
    4,
    1 & ((1 << 7) - 1),
    2,
    0,
    kExprEnd as u8,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTest_CodeNotWritableAfterCompilation_Test {
    pub base: MemoryProtectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTest_CodeNotWritableAfterCompilation_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryProtectionTest_CodeNotWritableAfterCompilation_Test),
    pub delete: unsafe fn(*mut MemoryProtectionTest_CodeNotWritableAfterCompilation_Test),
    pub SetUp: unsafe fn(*mut MemoryProtectionTest_CodeNotWritableAfterCompilation_Test),
    pub TearDown: unsafe fn(*mut MemoryProtectionTest_CodeNotWritableAfterCompilation_Test),
    pub TestBody: unsafe fn(*mut MemoryProtectionTest_CodeNotWritableAfterCompilation_Test),
    pub Setup: unsafe fn(
        *mut MemoryProtectionTest_CodeNotWritableAfterCompilation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryProtectionTest_CodeNotWritableAfterCompilation_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryProtectionTest_CodeNotWritableAfterCompilation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryProtectionTest_CodeNotWritableAfterCompilation_Test_vtable {
        destroy: MemoryProtectionTest_CodeNotWritableAfterCompilation_Test::dtor,
        delete: |p0| unsafe {
            MemoryProtectionTest_CodeNotWritableAfterCompilation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { MemoryProtectionTest::SetUp(p0 as *mut MemoryProtectionTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryProtectionTest_CodeNotWritableAfterCompilation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryProtectionTest_CodeNotWritableAfterCompilation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemoryProtectionTest::ctor(this as *mut MemoryProtectionTest);
        *(this as *mut *const rt::Table) =
            &raw const MemoryProtectionTest_CodeNotWritableAfterCompilation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MemoryProtectionTest::CompileModule(this as *mut MemoryProtectionTest);
        MemoryProtectionTest::AssertCodeEventuallyProtected(this as *mut MemoryProtectionTest);
    }
}

pub static MemoryProtectionTest_CodeNotWritableAfterCompilation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryProtectionTest_CodeNotWritableAfterCompilation_Test_test_info_() {
    *MemoryProtectionTest_CodeNotWritableAfterCompilation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c6fd);
        string::ctor_0(t_1.p(), c"MemoryProtectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeNotWritableAfterCompilation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_MemoryProtectionTest(),
            SuiteApiResolver_MemoryProtectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver_MemoryProtectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_c6fd::release({
                *t_4.p() = make_unique_7ad5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryProtectionTest_CodeNotWritableAfterCompilation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemoryProtectionTest::dtor(this as *mut MemoryProtectionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTest_CodeWritableWithinScope_Test {
    pub base: MemoryProtectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTest_CodeWritableWithinScope_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryProtectionTest_CodeWritableWithinScope_Test),
    pub delete: unsafe fn(*mut MemoryProtectionTest_CodeWritableWithinScope_Test),
    pub SetUp: unsafe fn(*mut MemoryProtectionTest_CodeWritableWithinScope_Test),
    pub TearDown: unsafe fn(*mut MemoryProtectionTest_CodeWritableWithinScope_Test),
    pub TestBody: unsafe fn(*mut MemoryProtectionTest_CodeWritableWithinScope_Test),
    pub Setup:
        unsafe fn(*mut MemoryProtectionTest_CodeWritableWithinScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryProtectionTest_CodeWritableWithinScope_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryProtectionTest_CodeWritableWithinScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryProtectionTest_CodeWritableWithinScope_Test_vtable {
        destroy: MemoryProtectionTest_CodeWritableWithinScope_Test::dtor,
        delete: |p0| unsafe {
            MemoryProtectionTest_CodeWritableWithinScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { MemoryProtectionTest::SetUp(p0 as *mut MemoryProtectionTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryProtectionTest_CodeWritableWithinScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryProtectionTest_CodeWritableWithinScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemoryProtectionTest::ctor(this as *mut MemoryProtectionTest);
        *(this as *mut *const rt::Table) =
            &raw const MemoryProtectionTest_CodeWritableWithinScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MemoryProtectionTest::CompileModule(this as *mut MemoryProtectionTest);
        let mut write_scope = rt::room!(CodeSpaceWriteScope);
        CodeSpaceWriteScope::ctor(&raw mut write_scope);
        let _write_scope = rt::guard(&raw mut write_scope);
        MemoryProtectionTest::WriteToCode(this as *mut MemoryProtectionTest);
    }
}

pub static MemoryProtectionTest_CodeWritableWithinScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryProtectionTest_CodeWritableWithinScope_Test_test_info_() {
    *MemoryProtectionTest_CodeWritableWithinScope_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a5b);
        string::ctor_0(t_1.p(), c"MemoryProtectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeWritableWithinScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    116,
                );
                t_2.live()
            },
            GetTypeId_MemoryProtectionTest(),
            SuiteApiResolver_MemoryProtectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver_MemoryProtectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                116,
            ),
            unique_ptr_3a5b::release({
                *t_4.p() = make_unique_2481();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryProtectionTest_CodeWritableWithinScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemoryProtectionTest::dtor(this as *mut MemoryProtectionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTest_CodeNotWritableAfterScope_Test {
    pub base: MemoryProtectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionTest_CodeNotWritableAfterScope_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryProtectionTest_CodeNotWritableAfterScope_Test),
    pub delete: unsafe fn(*mut MemoryProtectionTest_CodeNotWritableAfterScope_Test),
    pub SetUp: unsafe fn(*mut MemoryProtectionTest_CodeNotWritableAfterScope_Test),
    pub TearDown: unsafe fn(*mut MemoryProtectionTest_CodeNotWritableAfterScope_Test),
    pub TestBody: unsafe fn(*mut MemoryProtectionTest_CodeNotWritableAfterScope_Test),
    pub Setup:
        unsafe fn(*mut MemoryProtectionTest_CodeNotWritableAfterScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryProtectionTest_CodeNotWritableAfterScope_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryProtectionTest_CodeNotWritableAfterScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryProtectionTest_CodeNotWritableAfterScope_Test_vtable {
        destroy: MemoryProtectionTest_CodeNotWritableAfterScope_Test::dtor,
        delete: |p0| unsafe {
            MemoryProtectionTest_CodeNotWritableAfterScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { MemoryProtectionTest::SetUp(p0 as *mut MemoryProtectionTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryProtectionTest_CodeNotWritableAfterScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryProtectionTest_CodeNotWritableAfterScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemoryProtectionTest::ctor(this as *mut MemoryProtectionTest);
        *(this as *mut *const rt::Table) =
            &raw const MemoryProtectionTest_CodeNotWritableAfterScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MemoryProtectionTest::CompileModule(this as *mut MemoryProtectionTest);
        {
            let mut write_scope = rt::room!(CodeSpaceWriteScope);
            CodeSpaceWriteScope::ctor(&raw mut write_scope);
            let _write_scope = rt::guard(&raw mut write_scope);
            MemoryProtectionTest::WriteToCode(this as *mut MemoryProtectionTest);
        }
        MemoryProtectionTest::AssertCodeEventuallyProtected(this as *mut MemoryProtectionTest);
    }
}

pub static MemoryProtectionTest_CodeNotWritableAfterScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryProtectionTest_CodeNotWritableAfterScope_Test_test_info_() {
    *MemoryProtectionTest_CodeNotWritableAfterScope_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c10);
        string::ctor_0(t_1.p(), c"MemoryProtectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeNotWritableAfterScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            GetTypeId_MemoryProtectionTest(),
            SuiteApiResolver_MemoryProtectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver_MemoryProtectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                122,
            ),
            unique_ptr_1c10::release({
                *t_4.p() = make_unique_815f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryProtectionTest_CodeNotWritableAfterScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MemoryProtectionTest::dtor(this as *mut MemoryProtectionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedMemoryProtectionTestWithSignalHandling {
    pub base_MemoryProtectionTest: MemoryProtectionTest,
    pub base_WithParamInterface_tuple_bool_bool: WithParamInterface_tuple_bool_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedMemoryProtectionTestWithSignalHandling_vtable {
    pub destroy: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling),
    pub delete: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling),
    pub SetUp: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling),
    pub TearDown: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling),
    pub TestBody: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling),
    pub Setup:
        unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParameterizedMemoryProtectionTestWithSignalHandling_VTABLE: rt::Const<(
    rt::VTable<ParameterizedMemoryProtectionTestWithSignalHandling_vtable>,
    rt::VTable<WithParamInterface_tuple_bool_bool_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterizedMemoryProtectionTestWithSignalHandling_vtable {
            destroy: ParameterizedMemoryProtectionTestWithSignalHandling::dtor,
            delete: |p0| unsafe {
                ParameterizedMemoryProtectionTestWithSignalHandling::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MemoryProtectionTest::SetUp(p0 as *mut MemoryProtectionTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -144,
        type_info: std::ptr::null(),
        slots: WithParamInterface_tuple_bool_bool_vtable {
            destroy: |p0| unsafe {
                ParameterizedMemoryProtectionTestWithSignalHandling::dtor(
                    (p0 as *mut u8).sub(144) as *mut ParameterizedMemoryProtectionTestWithSignalHandling
                )
            },
            delete: |p0| unsafe {
                ParameterizedMemoryProtectionTestWithSignalHandling::dtor(
                    (p0 as *mut u8).sub(144) as *mut ParameterizedMemoryProtectionTestWithSignalHandling
                );
                rt::operator_delete((p0 as *mut u8).sub(144) as *mut rt::c_void);
            },
        },
    },
));

impl ParameterizedMemoryProtectionTestWithSignalHandling {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemoryProtectionTest::ctor(this as *mut MemoryProtectionTest);
        (*this).base_WithParamInterface_tuple_bool_bool = WithParamInterface_tuple_bool_bool::new();
        *(this as *mut *const rt::Table) =
            &raw const ParameterizedMemoryProtectionTestWithSignalHandling_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_tuple_bool_bool.vptr =
            &raw const ParameterizedMemoryProtectionTestWithSignalHandling_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface_tuple_bool_bool::dtor(&raw mut (*this).base_WithParamInterface_tuple_bool_bool);
        MemoryProtectionTest::dtor(this as *mut MemoryProtectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope {
    pub old_signal_handler_: sigaction,
    pub handled_signals_: i32,
    pub code_address_: *mut u8,
}

impl rt::Destroy for ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope) {
        ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope::dtor(this)
    }
}

impl ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).handled_signals_ = 0;
        (*this).code_address_ = std::ptr::null_mut::<u8>();
        rt::check!(
            (*ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope_current_handler_scope_.p())
                .is_null(),
            V8_Fatal,
            c"(current_handler_scope_) == nullptr"
        );
        *ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope_current_handler_scope_.p() = this;
        rt::large!(sa, sigaction);
        *(*sa).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(Self::HandleSignal as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*sa).sa_mask);
        (*sa).sa_flags = 0x10000000 | 4 | 0x08000000;
        let _cmp = CmpEQImpl_i32_i32(
            0,
            rt::sigaction(27i32, sa as *const rt::c_void, &raw mut (*this).old_signal_handler_ as *mut rt::c_void),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, &sa, &old_signal_handler_)");
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let _cmp = CmpEQImpl_a035(
            *ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope_current_handler_scope_.p(),
            this,
        );
        rt::check!(_cmp, V8_Fatal, c"current_handler_scope_ == this");
        *ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope_current_handler_scope_.p() =
            std::ptr::null_mut::<Self>();
        rt::sigaction(
            27i32,
            &raw const (*this).old_signal_handler_ as *const rt::c_void,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn SetAddressToWriteToOnSignal(this: *mut Self, address: *mut u8) {
        rt::check!((*this).code_address_.is_null(), V8_Fatal, c"(code_address_) == nullptr");
        rt::check!(!address.is_null(), V8_Fatal, c"(address) != nullptr");
        (*this).code_address_ = address;
    }

    #[inline]
    pub unsafe fn num_handled_signals(this: *const Self) -> i32 { (*this).handled_signals_ }

    #[inline]
    pub unsafe fn HandleSignal(signal: i32, p2: *mut siginfo_t, p3: *mut rt::c_void) {
        // We execute on POSIX only, so we just directly use {printf} and friends.
        if signal == 27 {
            rt::printf(c"Handled SIGPROF.\n".as_ptr(), rt::va!());
        } else {
            rt::printf(c"Handled unknown signal: %d.\n".as_ptr(), rt::va!(signal));
        }
        rt::check!(
            !(*ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope_current_handler_scope_.p())
                .is_null(),
            V8_Fatal,
            c"(current_handler_scope_) != nullptr"
        );
        let p_1 =
            &raw mut (**ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope_current_handler_scope_
                .p())
            .handled_signals_;
        *p_1 = (*p_1).wrapping_add(1);
        let write_address =
            (**ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope_current_handler_scope_.p())
                .code_address_;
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

// static
pub static ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope_current_handler_scope_: rt::Global<
    *mut ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope,
> = rt::Global::new(std::ptr::null_mut::<ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope>());

pub unsafe fn PrintMemoryProtectionAndSignalHandlingTestParam(
    ret: *mut string,
    mut info: TestParamInfo_tuple_bool_bool,
) {
    let write_in_signal_handler = *get_0_bool_bool(&raw mut info.param);
    let open_write_scope = *get_1_bool_bool(&raw mut info.param);
    {
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                string::ctor_0(
                    t_2.p(),
                    if write_in_signal_handler { c"Write".as_ptr() } else { c"NoWrite".as_ptr() },
                    rt::zeroed!(allocator_i8),
                );
                t_2.live()
            },
            c"_".as_ptr(),
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            ret,
            t_1.live(),
            if open_write_scope { c"WithScope".as_ptr() } else { c"NoScope".as_ptr() },
        );
    }
}

pub unsafe fn gtest_MemoryProtectionParameterizedMemoryProtectionTestWithSignalHandling_EvalGenerateName_(
    ret: *mut string,
    info: *const TestParamInfo_tuple_bool_bool,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(tuple_b129);
        {
            rt::temp!(t_2, ParamGenerator_bool);
            rt::temp!(t_3, ParamGenerator_bool);
            rt::temp!(t_1, CartesianProductHolder_bf7d);
            Combine_b8b1(
                t_1.p(),
                {
                    Bool(t_2.p());
                    t_2.live()
                },
                {
                    Bool(t_3.p());
                    t_3.live()
                },
            );
            make_tuple_17b5(&raw mut t, t_1.live(), Some(PrintMemoryProtectionAndSignalHandlingTestParam));
        }
        let _t = rt::guard(&raw mut t);
    }
    PrintMemoryProtectionAndSignalHandlingTestParam(ret, *info);
}

pub unsafe fn gtest_MemoryProtectionParameterizedMemoryProtectionTestWithSignalHandling_EvalGenerator_(
    ret: *mut ParamGenerator_tuple_bool_bool,
) {
    {
        rt::temp!(t_2, ParamGenerator_bool);
        rt::temp!(t_3, ParamGenerator_bool);
        rt::temp!(t_1, CartesianProductHolder_bf7d);
        Combine_b8b1(
            t_1.p(),
            {
                Bool(t_2.p());
                t_2.live()
            },
            {
                Bool(t_3.p());
                t_3.live()
            },
        );
        CartesianProductHolder_bf7d::to_ParamGenerator_tuple_bool_bool_bool_bool(ret, t_1.live());
    }
}

pub static gtest_MemoryProtectionParameterizedMemoryProtectionTestWithSignalHandling_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_MemoryProtectionParameterizedMemoryProtectionTestWithSignalHandling_dummy_() {
    *gtest_MemoryProtectionParameterizedMemoryProtectionTestWithSignalHandling_dummy_.p() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, string);
        ParameterizedTestSuiteInfo_b4c7::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_bdba(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    string::ctor_0(
                        t_1.p(),
                        c"ParameterizedMemoryProtectionTestWithSignalHandling".as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_3.live()
                        },
                        208,
                    );
                    t_2.live()
                },
            ),
            {
                string::ctor_0(t_4.p(), c"MemoryProtection".as_ptr(), rt::zeroed!(allocator_i8));
                t_4.live()
            },
            Some(gtest_MemoryProtectionParameterizedMemoryProtectionTestWithSignalHandling_EvalGenerator_),
            Some(gtest_MemoryProtectionParameterizedMemoryProtectionTestWithSignalHandling_EvalGenerateName_),
            c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
            208,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test {
    pub base: ParameterizedMemoryProtectionTestWithSignalHandling,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test_vtable {
    pub destroy: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test),
    pub delete: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test),
    pub SetUp: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test),
    pub TearDown: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test),
    pub TestBody: unsafe fn(*mut ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test),
    pub Setup: unsafe fn(
        *mut ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test_VTABLE: rt::Const<(
    rt::VTable<ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test_vtable>,
    rt::VTable<WithParamInterface_tuple_bool_bool_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test_vtable {
            destroy: ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test::dtor,
            delete: |p0| unsafe {
                ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MemoryProtectionTest::SetUp(p0 as *mut MemoryProtectionTest) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -144,
        type_info: std::ptr::null(),
        slots: WithParamInterface_tuple_bool_bool_vtable {
            destroy: |p0| unsafe {
                ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test::dtor(
                    (p0 as *mut u8).sub(144)
                        as *mut ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test,
                )
            },
            delete: |p0| unsafe {
                ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test::dtor(
                    (p0 as *mut u8).sub(144)
                        as *mut ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test,
                );
                rt::operator_delete((p0 as *mut u8).sub(144) as *mut rt::c_void);
            },
        },
    },
));

impl ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_b4c7::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_bdba(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(
                            t_1.p(),
                            c"ParameterizedMemoryProtectionTestWithSignalHandling".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            210,
                        );
                        t_2.live()
                    },
                ),
                c"ParameterizedMemoryProtectionTestWithSignalHandling".as_ptr(),
                c"TestSignalHandler".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_ad8d>()) as *mut TestMetaFactory_ad8d,
                    TestMetaFactory_ad8d::new(),
                ) as *mut TestMetaFactoryBase_tuple_bool_bool,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        210,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ParameterizedMemoryProtectionTestWithSignalHandling::ctor(
            this as *mut ParameterizedMemoryProtectionTestWithSignalHandling,
        );
        *(this as *mut *const rt::Table) =
            &raw const ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_WithParamInterface_tuple_bool_bool.vptr =
            &raw const ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test_VTABLE.0.1.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let _cmp = CmpEQImpl_const_i8_ptr_string_ref(c"threadsafe".as_ptr(), FLAGS_gtest_death_test_style.p());
        rt::check!(_cmp, V8_Fatal, c"\"threadsafe\" == ::testing::FLAGS_gtest_death_test_style");
        let write_in_signal_handler = *get_0_bool_bool_1094(WithParamInterface_tuple_bool_bool::GetParam());
        let open_write_scope = *get_1_bool_bool_1094(WithParamInterface_tuple_bool_bool::GetParam());
        MemoryProtectionTest::CompileModule(this as *mut MemoryProtectionTest);
        rt::large!(signal_handler_scope, ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope);
        ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope::ctor(signal_handler_scope);
        let _signal_handler_scope = rt::guard(signal_handler_scope);
        let _cmp = CmpEQImpl_i32_i32(
            0,
            ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope::num_handled_signals(
                signal_handler_scope,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == signal_handler_scope.num_handled_signals()");
        pthread_kill(pthread_self(), 27);
        let _cmp = CmpEQImpl_i32_i32(
            1,
            ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope::num_handled_signals(
                signal_handler_scope,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == signal_handler_scope.num_handled_signals()");
        let code_start_ptr: *mut u8 =
            WasmCode::instructions(MemoryProtectionTest::code(this as *const MemoryProtectionTest)).op_index(0);
        let code_start = *code_start_ptr;
        let _cmp = CmpNEImpl_i32_u8(0, code_start);
        rt::check!(_cmp, V8_Fatal, c"0 != code_start");
        if write_in_signal_handler {
            ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope::SetAddressToWriteToOnSignal(
                signal_handler_scope,
                code_start_ptr,
            );
        }
        // If the signal handler writes to protected code we expect a crash.
        // An exception is M1, where an open scope still has an effect in the signal
        // handler.
        let expect_crash: bool =
            write_in_signal_handler && MemoryProtectionTest::code_is_protected(this as *mut MemoryProtectionTest);
        if expect_crash {
            loop {
                if jump == 0 && AlwaysTrue() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t_4, PolymorphicMatcher_EndsWithMatcher_string);
                        rt::temp!(t_5, PolymorphicMatcher_HasSubstrMatcher_string);
                        rt::temp!(t_6, PolymorphicMatcher_HasSubstrMatcher_string);
                        rt::temp!(t_7, PolymorphicMatcher_HasSubstrMatcher_string);
                        rt::temp!(t_3, VariadicMatcher_AnyOfMatcherImpl_a380);
                        rt::temp!(t_2, Matcher_string_ref);
                        rt::temp!(t_1, Matcher_string_ref);
                        !DeathTest::Create(c"{ std::optional<CodeSpaceWriteScope> write_scope; if (open_write_scope) write_scope.emplace(); pthread_kill(pthread_self(), 27); base::OS::Sleep(base::TimeDelta::FromMilliseconds(10)); }".as_ptr(), {
                            MakeDeathTestMatcher_Matcher_string_ref(t_1.p(), {
                                VariadicMatcher_AnyOfMatcherImpl_a380::to_Matcher_string_ref_string_ref(t_2.p(), {
                                    AnyOf_22a8(t_3.p(), {
                                        testing_EndsWith_i8_array_i8_array_ref_5026_67bad(t_4.p(), c"Writing to code.\n".as_ptr() as *const [i8; 18]);
                                        t_4.live()
                                    }, {
                                        testing_HasSubstr_i8_array_i8_array_ref_5009_3b7bf(t_5.p(), c"Writing to code.\nAddressSanitizer:DEADLYSIGNAL".as_ptr() as *const [i8; 47]);
                                        t_5.live()
                                    }, {
                                        testing_HasSubstr_i8_array_i8_array_ref_5009_7ce60(t_6.p(), c"Writing to code.\nMemorySanitizer:DEADLYSIGNAL".as_ptr() as *const [i8; 46]);
                                        t_6.live()
                                    }, {
                                        testing_HasSubstr_i8_array_i8_array_ref_5009_bff40(t_7.p(), c"Writing to code.\nUndefinedBehaviorSanitizer:DEADLYSIGNAL".as_ptr() as *const [i8; 57]);
                                        t_7.live()
                                    });
                                    t_3.live()
                                });
                                t_2.live()
                            });
                            t_1.live()
                        }, c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(), 273, &raw mut gtest_dt)
                    } {
                        jump = 1;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                        match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                            DeathTest::OVERSEE_TEST => {
                                if !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            DeathTest::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                if AlwaysTrue() {
                                    {
                                        let mut write_scope = optional_CodeSpaceWriteScope::new();
                                        let _write_scope = rt::guard(&raw mut write_scope);
                                        if open_write_scope {
                                            optional_CodeSpaceWriteScope::emplace_0(&raw mut write_scope);
                                        }
                                        pthread_kill(pthread_self(), 27);
                                        OS::Sleep(TimeDelta::FromMilliseconds(10));
                                    }
                                }
                                DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                            }
                            _ => {}
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/wasm/memory-protection-unittest.cc".as_ptr(),
                            273,
                            DeathTest::LastMessage(),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                    return;
                }
                break;
            }
        } else {
            let mut write_scope = optional_CodeSpaceWriteScope::new();
            let _write_scope_2 = rt::guard(&raw mut write_scope);
            if open_write_scope {
                optional_CodeSpaceWriteScope::emplace_0(&raw mut write_scope);
            }
            // The signal handler does not write or code is not protected, hence this
            // should succeed.
            pthread_kill(pthread_self(), 27);
            let _cmp = CmpEQImpl_i32_i32(
                2,
                ParameterizedMemoryProtectionTestWithSignalHandling_SignalHandlerScope::num_handled_signals(
                    signal_handler_scope,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"2 == signal_handler_scope.num_handled_signals()");
            let _cmp = CmpEQImpl_i32_u8(if write_in_signal_handler { 0 } else { code_start as i32 }, *code_start_ptr);
            rt::check!(_cmp, V8_Fatal, c"write_in_signal_handler ? 0 : code_start == *code_start_ptr");
        }
    }
}

pub static ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test_gtest_registering_dummy_:
    rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test_gtest_registering_dummy_()
 {
    *ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test_gtest_registering_dummy_.p() =
        ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test::AddToRegistry();
}

impl ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ParameterizedMemoryProtectionTestWithSignalHandling::dtor(
            this as *mut ParameterizedMemoryProtectionTestWithSignalHandling,
        );
    }
}
